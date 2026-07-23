use std::error::Error;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GregorianDateComponent {
    Year,
    Month,
    Day,
}

impl GregorianDateComponent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Year => "year",
            Self::Month => "month",
            Self::Day => "day",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GregorianDateError {
    pub component: GregorianDateComponent,
    pub value: i64,
    pub minimum: i64,
    pub maximum: i64,
}

impl fmt::Display for GregorianDateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} {} is outside {}..={}",
            self.component.as_str(),
            self.value,
            self.minimum,
            self.maximum
        )
    }
}

impl Error for GregorianDateError {}

pub fn gregorian_month_length(year: i64, month: i64) -> Option<i64> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if is_gregorian_leap_year(year) => Some(29),
        2 => Some(28),
        _ => None,
    }
}

pub fn format_gregorian_date(
    year: i64,
    month: i64,
    day: i64,
) -> Result<String, GregorianDateError> {
    if !(1..=9999).contains(&year) {
        return Err(GregorianDateError {
            component: GregorianDateComponent::Year,
            value: year,
            minimum: 1,
            maximum: 9999,
        });
    }
    if !(1..=12).contains(&month) {
        return Err(GregorianDateError {
            component: GregorianDateComponent::Month,
            value: month,
            minimum: 1,
            maximum: 12,
        });
    }
    let maximum = gregorian_month_length(year, month).expect("validated Gregorian month");
    if !(1..=maximum).contains(&day) {
        return Err(GregorianDateError {
            component: GregorianDateComponent::Day,
            value: day,
            minimum: 1,
            maximum,
        });
    }
    Ok(format!("{year:04}-{month:02}-{day:02}"))
}

pub fn parse_gregorian_date(value: &str) -> Option<(i32, u32, u32)> {
    let value = value.trim();
    let mut parts = value.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some()
        || format_gregorian_date(i64::from(year), i64::from(month), i64::from(day))
            .ok()
            .as_deref()
            != Some(value)
    {
        return None;
    }
    Some((year, month, day))
}

pub fn parse_zoned_datetime_seconds(value: &str) -> Option<i64> {
    let value = value.trim();
    let (date, time_with_zone) = value.split_once('T')?;
    let (year, month, day) = parse_gregorian_date(date)?;
    let (time, offset_seconds) = split_utc_offset(time_with_zone)?;
    if time.len() != "00:00:00".len()
        || time.as_bytes().get(2) != Some(&b':')
        || time.as_bytes().get(5) != Some(&b':')
    {
        return None;
    }
    let hour = time.get(..2)?.parse::<u32>().ok()?;
    let minute = time.get(3..5)?.parse::<u32>().ok()?;
    let second = time.get(6..8)?.parse::<u32>().ok()?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let local_seconds =
        days_from_civil(year, month, day) * 86_400 + i64::from(hour * 3600 + minute * 60 + second);
    Some(local_seconds - offset_seconds)
}

fn split_utc_offset(value: &str) -> Option<(&str, i64)> {
    if let Some(time) = value.strip_suffix('Z') {
        return Some((time, 0));
    }
    let (offset_index, sign) = value
        .char_indices()
        .rev()
        .find(|(_, character)| *character == '+' || *character == '-')?;
    let time = &value[..offset_index];
    let offset = &value[offset_index + 1..];
    if offset.len() != "00:00".len() || offset.as_bytes().get(2) != Some(&b':') {
        return None;
    }
    let hours = offset.get(..2)?.parse::<i64>().ok()?;
    let minutes = offset.get(3..5)?.parse::<i64>().ok()?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    let seconds = hours * 3600 + minutes * 60;
    Some((time, if sign == '-' { -seconds } else { seconds }))
}

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = year - i32::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = (year - era * 400) as u32;
    let month = month as i32;
    let day_of_year =
        ((153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i32 - 1) as u32;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    i64::from(era) * 146_097 + i64::from(day_of_era) - 719_468
}

fn is_gregorian_leap_year(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::{
        format_gregorian_date, gregorian_month_length, parse_gregorian_date,
        parse_zoned_datetime_seconds, GregorianDateComponent, GregorianDateError,
    };

    #[test]
    fn formats_valid_gregorian_dates_and_leap_days() {
        assert_eq!(
            format_gregorian_date(2026, 7, 21).as_deref(),
            Ok("2026-07-21")
        );
        assert_eq!(
            format_gregorian_date(2000, 2, 29).as_deref(),
            Ok("2000-02-29")
        );
        assert_eq!(gregorian_month_length(1900, 2), Some(28));
        assert_eq!(gregorian_month_length(2000, 2), Some(29));
    }

    #[test]
    fn reports_the_invalid_gregorian_component() {
        assert_eq!(
            format_gregorian_date(0, 1, 1),
            Err(GregorianDateError {
                component: GregorianDateComponent::Year,
                value: 0,
                minimum: 1,
                maximum: 9999,
            })
        );
        assert_eq!(
            format_gregorian_date(2026, 2, 29),
            Err(GregorianDateError {
                component: GregorianDateComponent::Day,
                value: 29,
                minimum: 1,
                maximum: 28,
            })
        );
    }

    #[test]
    fn parses_only_exact_gregorian_dates_and_zoned_second_precision_datetimes() {
        assert_eq!(parse_gregorian_date("2024-02-29"), Some((2024, 2, 29)));
        assert_eq!(parse_gregorian_date("2024-02-30"), None);
        assert_eq!(parse_gregorian_date("2024-2-9"), None);

        let local = parse_zoned_datetime_seconds("2024-01-01T00:00:00+09:00");
        let utc = parse_zoned_datetime_seconds("2023-12-31T15:00:00Z");
        assert_eq!(local, utc);
        for invalid in [
            "2024-02-30T00:00:00Z",
            "2024-01-01T24:00:00Z",
            "2024-01-01T00:60:00Z",
            "2024-01-01T00:00:60Z",
            "2024-01-01T0:00:00Z",
            "2024-01-01T00:00:00",
            "2024-01-01T00:00:00+9:00",
        ] {
            assert_eq!(parse_zoned_datetime_seconds(invalid), None, "{invalid}");
        }
    }
}
