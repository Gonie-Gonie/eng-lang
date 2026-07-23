use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::ast::{AstItem, PromotionDecl, PromotionKind};
use crate::parser::ParseContext;
use crate::quantities::{
    all_quantity_completions, candidates_for_unit, normalize_unit, parse_numeric_literal,
};
use crate::semantic::{read_only_io_expression, unit_compatible_with_quantity, ArgValueInfo};
use crate::source::SourceSpan;
use crate::units::{convert_unit_delta_value, convert_unit_value};
use crate::Diagnostic;
use serde_json::Value as JsonValue;
use toml::Value as TomlValue;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaColumn {
    pub name: String,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub default_value: Option<String>,
    pub is_index: bool,
    pub optional: bool,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SchemaConstraint {
    pub text: String,
    pub span: SourceSpan,
    pub execution_plan: Option<SchemaConstraintPlan>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SchemaConstraintValue {
    pub literal: String,
    pub value: f64,
    pub unit: Option<String>,
    pub span: SourceSpan,
    pub unit_span: Option<SourceSpan>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SchemaConstraintOperator {
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
}

impl SchemaConstraintOperator {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GreaterThan => ">",
            Self::GreaterThanOrEqual => ">=",
            Self::LessThan => "<",
            Self::LessThanOrEqual => "<=",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SchemaConstraintPlan {
    Monotonic {
        column: String,
        column_span: SourceSpan,
    },
    Between {
        column: String,
        column_span: SourceSpan,
        lower: SchemaConstraintValue,
        upper: SchemaConstraintValue,
    },
    Bound {
        column: String,
        column_span: SourceSpan,
        operator: SchemaConstraintOperator,
        operator_span: SourceSpan,
        threshold: SchemaConstraintValue,
    },
}

impl SchemaConstraintPlan {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Monotonic { .. } => "monotonic",
            Self::Between { .. } => "between",
            Self::Bound { .. } => "bound",
        }
    }

    pub fn target(&self) -> &str {
        match self {
            Self::Monotonic { column, .. }
            | Self::Between { column, .. }
            | Self::Bound { column, .. } => column,
        }
    }

    pub fn target_span(&self) -> SourceSpan {
        match self {
            Self::Monotonic { column_span, .. }
            | Self::Between { column_span, .. }
            | Self::Bound { column_span, .. } => *column_span,
        }
    }

    pub fn operator(&self) -> Option<SchemaConstraintOperator> {
        match self {
            Self::Bound { operator, .. } => Some(*operator),
            _ => None,
        }
    }

    pub fn lower_bound(&self) -> Option<&SchemaConstraintValue> {
        match self {
            Self::Between { lower, .. } => Some(lower),
            _ => None,
        }
    }

    pub fn upper_bound(&self) -> Option<&SchemaConstraintValue> {
        match self {
            Self::Between { upper, .. } => Some(upper),
            _ => None,
        }
    }

    pub fn threshold(&self) -> Option<&SchemaConstraintValue> {
        match self {
            Self::Bound { threshold, .. } => Some(threshold),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MissingPolicyDuration {
    pub literal: String,
    pub value: f64,
    pub unit: String,
    pub seconds: f64,
    pub key_span: SourceSpan,
    pub span: SourceSpan,
    pub unit_span: SourceSpan,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MissingPolicyPlan {
    Error {
        method_span: SourceSpan,
    },
    Interpolate {
        method_span: SourceSpan,
        max_gap: Option<MissingPolicyDuration>,
    },
}

impl MissingPolicyPlan {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Error { .. } => "error",
            Self::Interpolate { .. } => "interpolate",
        }
    }

    pub fn method_span(&self) -> SourceSpan {
        match self {
            Self::Error { method_span } | Self::Interpolate { method_span, .. } => *method_span,
        }
    }

    pub fn max_gap(&self) -> Option<&MissingPolicyDuration> {
        match self {
            Self::Interpolate { max_gap, .. } => max_gap.as_ref(),
            Self::Error { .. } => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MissingPolicy {
    pub column: String,
    pub column_span: SourceSpan,
    pub policy: String,
    pub policy_span: SourceSpan,
    pub execution_plan: Option<MissingPolicyPlan>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SchemaInfo {
    pub name: String,
    pub span: SourceSpan,
    pub columns: Vec<SchemaColumn>,
    pub constraints: Vec<SchemaConstraint>,
    pub missing_policies: Vec<MissingPolicy>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CsvPromotion {
    pub binding: String,
    pub binding_span: Option<SourceSpan>,
    pub expression_span: Option<SourceSpan>,
    pub promote_span: Option<SourceSpan>,
    pub format_span: Option<SourceSpan>,
    pub records_span: Option<SourceSpan>,
    pub as_span: Option<SourceSpan>,
    pub source_format: String,
    pub schema_name: String,
    pub schema_span: Option<SourceSpan>,
    pub source_literal: String,
    pub source_span: Option<SourceSpan>,
    pub source_value: String,
    pub resolved_path: String,
    pub source_hash: Option<String>,
    pub headers: Vec<String>,
    pub row_count: usize,
    pub missing_columns: Vec<String>,
    pub optional_missing_columns: Vec<String>,
    pub json_source_binding: Option<String>,
    pub json_records_field: Option<String>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigTypeMismatch {
    pub field: String,
    pub expected: String,
    pub actual: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigPromotion {
    pub binding: String,
    pub binding_span: Option<SourceSpan>,
    pub expression_span: Option<SourceSpan>,
    pub promote_span: Option<SourceSpan>,
    pub format_span: Option<SourceSpan>,
    pub records_span: Option<SourceSpan>,
    pub as_span: Option<SourceSpan>,
    pub format: String,
    pub schema_name: String,
    pub schema_span: Option<SourceSpan>,
    pub source_literal: String,
    pub source_span: Option<SourceSpan>,
    pub source_value: String,
    pub resolved_path: String,
    pub source_hash: Option<String>,
    pub field_count: usize,
    pub missing_fields: Vec<String>,
    pub unknown_fields: Vec<String>,
    pub null_fields: Vec<String>,
    pub optional_fields: Vec<String>,
    pub optional_missing_fields: Vec<String>,
    pub optional_null_fields: Vec<String>,
    pub nested_object_fields: Vec<String>,
    pub array_fields: Vec<String>,
    pub default_fields: Vec<String>,
    pub defaulted_fields: Vec<String>,
    pub type_mismatches: Vec<ConfigTypeMismatch>,
    pub status: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SchemaAnalysis {
    pub schemas: Vec<SchemaInfo>,
    pub csv_promotions: Vec<CsvPromotion>,
    pub config_promotions: Vec<ConfigPromotion>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RawConfigSource {
    format: String,
    source_value: String,
    resolved_path: PathBuf,
    runtime_bound: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum TablePromotionSource {
    Csv {
        source_literal: String,
    },
    JsonRecords {
        source_literal: String,
        source_binding: String,
        records_field: String,
    },
}

fn analyze_schema_constraints(schemas: &mut [SchemaInfo], diagnostics: &mut Vec<Diagnostic>) {
    for schema in schemas {
        let columns = &schema.columns;
        for constraint in &mut schema.constraints {
            let Some(plan) = parse_schema_constraint_plan(constraint) else {
                diagnostics.push(
                    Diagnostic::error(
                        "E-SCHEMA-CONSTRAINT-001",
                        constraint.line,
                        &format!(
                            "Schema constraint `{}` is not a supported executable form.",
                            constraint.text
                        ),
                        Some(
                            "Use `<column> is monotonic`, `<column> between <value> and <value>`, or `<column> >=|>|<=|< <value>`.",
                        ),
                    )
                    .with_source_span(constraint.span),
                );
                continue;
            };

            validate_schema_constraint_plan(schema.name.as_str(), columns, &plan, diagnostics);
            constraint.execution_plan = Some(plan);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MissingPolicyPlanErrorKind {
    UnsupportedForm,
    InvalidMaxGap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct MissingPolicyPlanError {
    kind: MissingPolicyPlanErrorKind,
    span: SourceSpan,
}

fn analyze_schema_missing_policies(schemas: &mut [SchemaInfo], diagnostics: &mut Vec<Diagnostic>) {
    for schema in schemas {
        let columns = &schema.columns;
        for policy in &mut schema.missing_policies {
            let plan = match parse_missing_policy_plan(policy) {
                Ok(plan) => plan,
                Err(error) => {
                    let (code, message, help) = match error.kind {
                        MissingPolicyPlanErrorKind::UnsupportedForm => (
                            "E-SCHEMA-MISSING-002",
                            format!(
                                "Missing policy `{}` is not a supported executable form.",
                                policy.policy
                            ),
                            "Use `error`, `interpolate`, or `interpolate max_gap=<positive Duration>`.",
                        ),
                        MissingPolicyPlanErrorKind::InvalidMaxGap => (
                            "E-SCHEMA-MISSING-004",
                            format!(
                                "Missing policy max_gap in `{}` is not a positive finite Duration.",
                                policy.policy
                            ),
                            "Use a positive duration such as `max_gap=10 min`.",
                        ),
                    };
                    diagnostics.push(
                        Diagnostic::error(code, policy.line, &message, Some(help))
                            .with_source_span(error.span),
                    );
                    continue;
                }
            };

            validate_missing_policy_plan(schema.name.as_str(), columns, policy, &plan, diagnostics);
            policy.execution_plan = Some(plan);
        }
    }
}

fn parse_missing_policy_plan(
    policy: &MissingPolicy,
) -> Result<MissingPolicyPlan, MissingPolicyPlanError> {
    const ERROR: &str = "error";
    const INTERPOLATE: &str = "interpolate";
    const MAX_GAP: &str = "max_gap";

    let text = policy.policy.as_str();
    if text == ERROR {
        return Ok(MissingPolicyPlan::Error {
            method_span: missing_policy_child_span(policy.policy_span, 0, ERROR.len()),
        });
    }
    if text == INTERPOLATE {
        return Ok(MissingPolicyPlan::Interpolate {
            method_span: missing_policy_child_span(policy.policy_span, 0, INTERPOLATE.len()),
            max_gap: None,
        });
    }
    let Some(after_method) = text.strip_prefix(INTERPOLATE) else {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::UnsupportedForm,
            span: policy.policy_span,
        });
    };
    if !after_method.starts_with(char::is_whitespace) {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::UnsupportedForm,
            span: policy.policy_span,
        });
    }

    let key_start = skip_missing_policy_whitespace(text, INTERPOLATE.len());
    if !text[key_start..].starts_with(MAX_GAP) {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::UnsupportedForm,
            span: missing_policy_child_span(policy.policy_span, key_start, text.len()),
        });
    }
    let key_end = key_start + MAX_GAP.len();
    let equals_index = skip_missing_policy_whitespace(text, key_end);
    if text.as_bytes().get(equals_index) != Some(&b'=') {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::UnsupportedForm,
            span: missing_policy_child_span(policy.policy_span, key_start, text.len()),
        });
    }
    let duration_start = skip_missing_policy_whitespace(text, equals_index + 1);
    let Some((duration_start, duration_end)) = trimmed_range(text, duration_start, text.len())
    else {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::InvalidMaxGap,
            span: missing_policy_child_span(policy.policy_span, key_start, text.len()),
        });
    };
    let literal = &text[duration_start..duration_end];
    let duration_span = missing_policy_child_span(policy.policy_span, duration_start, duration_end);
    let Some((value, Some(unit))) = parse_numeric_literal(literal) else {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::InvalidMaxGap,
            span: duration_span,
        });
    };
    let unit_start = literal.rfind(unit.as_str()).unwrap_or(0) + duration_start;
    let unit_span =
        missing_policy_child_span(policy.policy_span, unit_start, unit_start + unit.len());
    let Some(seconds) = convert_unit_value(value, &unit, "s") else {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::InvalidMaxGap,
            span: unit_span,
        });
    };
    if !value.is_finite() || value <= 0.0 || !seconds.is_finite() || seconds <= 0.0 {
        return Err(MissingPolicyPlanError {
            kind: MissingPolicyPlanErrorKind::InvalidMaxGap,
            span: duration_span,
        });
    }

    Ok(MissingPolicyPlan::Interpolate {
        method_span: missing_policy_child_span(policy.policy_span, 0, INTERPOLATE.len()),
        max_gap: Some(MissingPolicyDuration {
            literal: literal.to_owned(),
            value,
            unit,
            seconds,
            key_span: missing_policy_child_span(policy.policy_span, key_start, key_end),
            span: duration_span,
            unit_span,
        }),
    })
}

fn validate_missing_policy_plan(
    schema_name: &str,
    columns: &[SchemaColumn],
    policy: &MissingPolicy,
    plan: &MissingPolicyPlan,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(column) = columns.iter().find(|column| column.name == policy.column) else {
        diagnostics.push(
            Diagnostic::error(
                "E-SCHEMA-MISSING-001",
                policy.line,
                &format!(
                    "Missing policy references unknown column `{}` in schema `{schema_name}`.",
                    policy.column
                ),
                Some("Add the column to the schema or correct the missing policy target."),
            )
            .with_source_span(policy.column_span),
        );
        return;
    };

    let MissingPolicyPlan::Interpolate { max_gap, .. } = plan else {
        return;
    };
    if !schema_constraint_column_is_numeric(column) {
        diagnostics.push(
            Diagnostic::error(
                "E-SCHEMA-MISSING-003",
                policy.line,
                &format!(
                    "Interpolation target `{}` has non-numeric type `{}`.",
                    column.name, column.type_name
                ),
                Some("Use `interpolate` only on numeric schema columns, or use `error`."),
            )
            .with_source_span(policy.column_span),
        );
    }
    if let Some(max_gap) = max_gap {
        let has_time_index = columns
            .iter()
            .any(|column| column.type_name == "DateTime" && column.is_index);
        if !has_time_index {
            diagnostics.push(
                Diagnostic::error(
                    "E-SCHEMA-MISSING-003",
                    policy.line,
                    &format!(
                        "Missing policy max_gap for `{}` requires a `DateTime index` column.",
                        column.name
                    ),
                    Some("Add a `DateTime index` column or omit `max_gap` for row-based interpolation."),
                )
                .with_source_span(max_gap.key_span),
            );
        }
    }
}

fn skip_missing_policy_whitespace(text: &str, mut index: usize) -> usize {
    while text
        .as_bytes()
        .get(index)
        .is_some_and(u8::is_ascii_whitespace)
    {
        index += 1;
    }
    index
}

fn missing_policy_child_span(parent: SourceSpan, start: usize, end: usize) -> SourceSpan {
    SourceSpan::new_in_source(
        parent.source_id,
        parent.start + start,
        parent.start + end,
        parent.line,
        parent.column + start,
    )
}

fn parse_schema_constraint_plan(constraint: &SchemaConstraint) -> Option<SchemaConstraintPlan> {
    const MONOTONIC_SUFFIX: &str = " is monotonic";
    const BETWEEN_SEPARATOR: &str = " between ";
    const AND_SEPARATOR: &str = " and ";

    let text = constraint.text.as_str();
    if let Some(column) = text.strip_suffix(MONOTONIC_SUFFIX) {
        let (column_start, column_end) = trimmed_range(text, 0, column.len())?;
        return Some(SchemaConstraintPlan::Monotonic {
            column: text[column_start..column_end].to_owned(),
            column_span: schema_constraint_child_span(constraint.span, column_start, column_end),
        });
    }

    if let Some(between_start) = text.find(BETWEEN_SEPARATOR) {
        let bounds_start = between_start + BETWEEN_SEPARATOR.len();
        let and_relative = text[bounds_start..].find(AND_SEPARATOR)?;
        let and_start = bounds_start + and_relative;
        let upper_start = and_start + AND_SEPARATOR.len();
        let (column_start, column_end) = trimmed_range(text, 0, between_start)?;
        let lower_range = trimmed_range(text, bounds_start, and_start)?;
        let upper_range = trimmed_range(text, upper_start, text.len())?;
        return Some(SchemaConstraintPlan::Between {
            column: text[column_start..column_end].to_owned(),
            column_span: schema_constraint_child_span(constraint.span, column_start, column_end),
            lower: parse_schema_constraint_value(constraint.span, text, lower_range)?,
            upper: parse_schema_constraint_value(constraint.span, text, upper_range)?,
        });
    }

    for (symbol, operator) in [
        (">=", SchemaConstraintOperator::GreaterThanOrEqual),
        ("<=", SchemaConstraintOperator::LessThanOrEqual),
        (">", SchemaConstraintOperator::GreaterThan),
        ("<", SchemaConstraintOperator::LessThan),
    ] {
        let Some(operator_start) = text.find(symbol) else {
            continue;
        };
        let threshold_start = operator_start + symbol.len();
        let (column_start, column_end) = trimmed_range(text, 0, operator_start)?;
        let threshold_range = trimmed_range(text, threshold_start, text.len())?;
        return Some(SchemaConstraintPlan::Bound {
            column: text[column_start..column_end].to_owned(),
            column_span: schema_constraint_child_span(constraint.span, column_start, column_end),
            operator,
            operator_span: schema_constraint_child_span(
                constraint.span,
                operator_start,
                operator_start + symbol.len(),
            ),
            threshold: parse_schema_constraint_value(constraint.span, text, threshold_range)?,
        });
    }

    None
}

fn parse_schema_constraint_value(
    constraint_span: SourceSpan,
    text: &str,
    range: (usize, usize),
) -> Option<SchemaConstraintValue> {
    let (start, end) = range;
    let literal = text.get(start..end)?;
    let (value, unit) = parse_numeric_literal(literal)?;
    if !value.is_finite() {
        return None;
    }
    let unit_span = unit.as_deref().and_then(|unit| {
        let unit_start = literal.rfind(unit)? + start;
        Some(schema_constraint_child_span(
            constraint_span,
            unit_start,
            unit_start + unit.len(),
        ))
    });
    Some(SchemaConstraintValue {
        literal: literal.to_owned(),
        value,
        unit,
        span: schema_constraint_child_span(constraint_span, start, end),
        unit_span,
    })
}

fn validate_schema_constraint_plan(
    schema_name: &str,
    columns: &[SchemaColumn],
    plan: &SchemaConstraintPlan,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(column) = columns.iter().find(|column| column.name == plan.target()) else {
        diagnostics.push(
            Diagnostic::error(
                "E-SCHEMA-CONSTRAINT-002",
                plan.target_span().line,
                &format!(
                    "Schema constraint references unknown column `{}` in schema `{schema_name}`.",
                    plan.target()
                ),
                Some("Add the column to the schema or correct the constraint target."),
            )
            .with_source_span(plan.target_span()),
        );
        return;
    };

    match plan {
        SchemaConstraintPlan::Monotonic { .. } => {
            if column.type_name != "DateTime" {
                diagnostics.push(
                    Diagnostic::error(
                        "E-SCHEMA-CONSTRAINT-003",
                        plan.target_span().line,
                        &format!(
                            "Monotonic schema constraint target `{}` has type `{}` instead of `DateTime`.",
                            column.name, column.type_name
                        ),
                        Some("Use `is monotonic` on a DateTime column."),
                    )
                    .with_source_span(plan.target_span()),
                );
            }
        }
        SchemaConstraintPlan::Between { lower, upper, .. } => {
            if !schema_constraint_column_is_numeric(column) {
                push_non_numeric_schema_constraint_diagnostic(column, plan, diagnostics);
                return;
            }
            let converted_lower = validate_schema_constraint_value(column, lower, diagnostics);
            let converted_upper = validate_schema_constraint_value(column, upper, diagnostics);
            if let (Some(converted_lower), Some(converted_upper)) =
                (converted_lower, converted_upper)
            {
                if converted_lower > converted_upper {
                    diagnostics.push(
                        Diagnostic::error(
                            "E-SCHEMA-CONSTRAINT-005",
                            plan.target_span().line,
                            &format!(
                                "Schema constraint lower bound is greater than its upper bound after unit conversion for `{}`.",
                                column.name
                            ),
                            Some("Choose an inclusive lower bound that is less than or equal to the upper bound."),
                        )
                        .with_source_span(schema_constraint_bounds_span(lower, upper)),
                    );
                }
            }
        }
        SchemaConstraintPlan::Bound { threshold, .. } => {
            if !schema_constraint_column_is_numeric(column) {
                push_non_numeric_schema_constraint_diagnostic(column, plan, diagnostics);
                return;
            }
            validate_schema_constraint_value(column, threshold, diagnostics);
        }
    }
}

fn push_non_numeric_schema_constraint_diagnostic(
    column: &SchemaColumn,
    plan: &SchemaConstraintPlan,
    diagnostics: &mut Vec<Diagnostic>,
) {
    diagnostics.push(
        Diagnostic::error(
            "E-SCHEMA-CONSTRAINT-003",
            plan.target_span().line,
            &format!(
                "Numeric schema constraint target `{}` has non-numeric type `{}`.",
                column.name, column.type_name
            ),
            Some("Use `between` and comparison bounds only on numeric schema columns."),
        )
        .with_source_span(plan.target_span()),
    );
}

fn validate_schema_constraint_value(
    column: &SchemaColumn,
    value: &SchemaConstraintValue,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<f64> {
    if let Some(unit) = value.unit.as_deref() {
        let is_registered = !candidates_for_unit(unit).is_empty();
        if is_registered && !schema_constraint_unit_matches_type(&column.type_name, unit) {
            diagnostics.push(
                Diagnostic::error(
                    "E-SCHEMA-CONSTRAINT-004",
                    value.span.line,
                    &format!(
                        "Constraint value `{}` is not compatible with `{}` column `{}`.",
                        value.literal, column.type_name, column.name
                    ),
                    Some("Use a unit compatible with the constrained column quantity."),
                )
                .with_source_span(value.unit_span.unwrap_or(value.span)),
            );
            return None;
        }
    }

    let Some(converted) = schema_constraint_value_in_column_unit(column, value) else {
        diagnostics.push(
            Diagnostic::error(
                "E-SCHEMA-CONSTRAINT-004",
                value.span.line,
                &format!(
                    "Constraint value `{}` cannot be converted to the display unit of column `{}`.",
                    value.literal, column.name
                ),
                Some("Use the schema column unit or another registered compatible unit."),
            )
            .with_source_span(value.unit_span.unwrap_or(value.span)),
        );
        return None;
    };
    Some(converted)
}

fn schema_constraint_value_in_column_unit(
    column: &SchemaColumn,
    value: &SchemaConstraintValue,
) -> Option<f64> {
    let Some(source_unit) = value.unit.as_deref() else {
        return Some(value.value);
    };
    let target_unit = schema_constraint_column_unit(column)?;
    if column.type_name == "TemperatureDelta" {
        convert_unit_delta_value(value.value, source_unit, target_unit)
    } else {
        convert_unit_value(value.value, source_unit, target_unit)
    }
}

fn schema_constraint_column_unit(column: &SchemaColumn) -> Option<&str> {
    column.unit.as_deref().or_else(|| {
        all_quantity_completions()
            .iter()
            .find(|completion| completion.quantity_kind == column.type_name)
            .map(|completion| completion.canonical_unit)
            .or_else(|| {
                matches!(column.type_name.as_str(), "Int" | "Float" | "Number").then_some("1")
            })
    })
}

fn schema_constraint_unit_matches_type(type_name: &str, unit: &str) -> bool {
    if matches!(type_name, "Int" | "Float" | "Number") {
        return normalize_unit(unit) == "1";
    }
    unit_compatible_with_quantity(type_name, unit)
}

fn schema_constraint_column_is_numeric(column: &SchemaColumn) -> bool {
    matches!(column.type_name.as_str(), "Int" | "Float" | "Number")
        || all_quantity_completions()
            .iter()
            .any(|completion| completion.quantity_kind == column.type_name)
}

fn schema_constraint_bounds_span(
    lower: &SchemaConstraintValue,
    upper: &SchemaConstraintValue,
) -> SourceSpan {
    SourceSpan::new_in_source(
        lower.span.source_id,
        lower.span.start,
        upper.span.end,
        lower.span.line,
        lower.span.column,
    )
}

fn trimmed_range(text: &str, start: usize, end: usize) -> Option<(usize, usize)> {
    let value = text.get(start..end)?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let leading = value.len() - value.trim_start().len();
    let trimmed_start = start + leading;
    Some((trimmed_start, trimmed_start + trimmed.len()))
}

fn schema_constraint_child_span(parent: SourceSpan, start: usize, end: usize) -> SourceSpan {
    SourceSpan::new_in_source(
        parent.source_id,
        parent.start + start,
        parent.start + end,
        parent.line,
        parent.column + start,
    )
}

pub fn analyze_schema(
    program: &crate::parser::ParsedProgram,
    source_base: Option<&Path>,
    arg_values: &[ArgValueInfo],
) -> SchemaAnalysis {
    let mut schemas: Vec<SchemaInfo> = Vec::new();
    let mut csv_promotions = Vec::new();
    let mut config_promotions = Vec::new();
    let mut diagnostics = Vec::new();
    let mut current_schema_index: Option<usize> = None;
    let raw_config_sources = collect_raw_config_sources(program, source_base, arg_values);

    for item in &program.items {
        match item {
            AstItem::Schema(schema) => {
                schemas.push(SchemaInfo {
                    name: schema.name.clone(),
                    span: schema.name_span,
                    columns: Vec::new(),
                    constraints: Vec::new(),
                    missing_policies: Vec::new(),
                    line: schema.span.line,
                });
                current_schema_index = Some(schemas.len() - 1);
            }
            AstItem::Script(_) => current_schema_index = None,
            AstItem::ExplicitDecl(declaration) if declaration.context == ParseContext::Schema => {
                if let Some(schema_index) = current_schema_index {
                    let (type_name, optional) = schema_column_type(&declaration.type_name);
                    schemas[schema_index].columns.push(SchemaColumn {
                        name: declaration.name.clone(),
                        type_name,
                        type_span: declaration.type_span,
                        unit: declaration.unit.clone(),
                        unit_span: declaration.unit_span,
                        default_value: declaration.expression.clone(),
                        is_index: declaration
                            .type_name
                            .split_whitespace()
                            .any(|part| part == "index"),
                        optional,
                        line: declaration.line,
                        span: declaration.span,
                    });
                }
            }
            AstItem::Constraint(constraint) => {
                if let Some(schema_index) = current_schema_index {
                    schemas[schema_index].constraints.push(SchemaConstraint {
                        text: constraint.text.clone(),
                        span: constraint.text_span,
                        execution_plan: None,
                        line: constraint.line,
                    });
                }
            }
            AstItem::MissingPolicy(policy) => {
                if let Some(schema_index) = current_schema_index {
                    schemas[schema_index].missing_policies.push(MissingPolicy {
                        column: policy.column.clone(),
                        column_span: policy.span,
                        policy: policy.policy.clone(),
                        policy_span: policy.policy_span,
                        execution_plan: None,
                        line: policy.line,
                    });
                }
            }
            _ => {}
        }
    }

    analyze_schema_constraints(&mut schemas, &mut diagnostics);
    analyze_schema_missing_policies(&mut schemas, &mut diagnostics);

    for item in &program.items {
        let AstItem::FastBinding(binding) = item else {
            continue;
        };
        let Some(promotion) = binding.promotion.as_ref() else {
            continue;
        };
        let Some(source) = table_promotion_source(promotion) else {
            continue;
        };
        let schema_name = promotion.schema_name.clone();
        let source_format = match &source {
            TablePromotionSource::Csv { .. } => "csv",
            TablePromotionSource::JsonRecords { .. } => "json_records",
        }
        .to_owned();
        let source_literal = match &source {
            TablePromotionSource::Csv { source_literal } => source_literal.clone(),
            TablePromotionSource::JsonRecords { source_literal, .. } => source_literal.clone(),
        };
        let json_source_binding = match &source {
            TablePromotionSource::JsonRecords { source_binding, .. } => {
                Some(source_binding.clone())
            }
            TablePromotionSource::Csv { .. } => None,
        };
        let json_records_field = match &source {
            TablePromotionSource::JsonRecords { records_field, .. } => Some(records_field.clone()),
            TablePromotionSource::Csv { .. } => None,
        };
        let schema = schemas
            .iter()
            .find(|candidate| candidate.name == schema_name);
        if schema.is_none() {
            diagnostics.push(
                Diagnostic::error(
                    "E-SCHEMA-PROMOTE-001",
                    binding.line,
                    &format!("Table promotion references unknown schema `{schema_name}`."),
                    Some("Define the schema before the promote expression."),
                )
                .with_source_span(promotion.schema_span),
            );
        }
        let mut headers = Vec::new();
        let mut row_count = 0usize;
        let mut source_hash = None;

        let (source_value, resolved_path, source_ready) = match &source {
            TablePromotionSource::Csv { source_literal } => {
                let source_value = match resolve_source_value(source_literal, arg_values) {
                    Ok(value) => value,
                    Err(arg_name) => {
                        diagnostics.push(Diagnostic::error(
                            "E-ARGS-CSV-001",
                            binding.line,
                            &format!(
                                "CSV promotion path references `args.{arg_name}`, but no value is available."
                            ),
                            Some("Provide the field with `--<name> <value>` or add a default in `args { ... }`."),
                        ).with_source_span(promotion.source_span));
                        csv_promotions.push(CsvPromotion {
                            binding: binding.name.clone(),
                            binding_span: Some(binding.span),
                            expression_span: Some(binding.expression_span),
                            promote_span: Some(promotion.promote_span),
                            format_span: Some(promotion.format_span),
                            records_span: promotion.records_span,
                            as_span: Some(promotion.as_span),
                            source_format,
                            schema_name,
                            schema_span: Some(promotion.schema_span),
                            source_literal: source_literal.clone(),
                            source_span: Some(promotion.source_span),
                            source_value: String::new(),
                            resolved_path: String::new(),
                            source_hash: None,
                            headers,
                            row_count,
                            missing_columns: Vec::new(),
                            optional_missing_columns: Vec::new(),
                            json_source_binding,
                            json_records_field,
                            line: binding.line,
                        });
                        continue;
                    }
                };
                let resolved_path = resolve_csv_path(source_base, &source_value);
                let source_ready = match read_csv_header(&resolved_path) {
                    Ok(csv) => {
                        headers = csv.headers;
                        row_count = csv.row_count;
                        source_hash = Some(csv.source_hash);
                        true
                    }
                    Err(error) => {
                        diagnostics.push(
                            Diagnostic::error(
                                "E-SCHEMA-CSV-001",
                                binding.line,
                                &format!("Cannot read CSV source `{source_value}`: {error}."),
                                Some("Check that the path is relative to the .eng source file."),
                            )
                            .with_source_span(promotion.source_span),
                        );
                        false
                    }
                };
                (source_value, resolved_path, source_ready)
            }
            TablePromotionSource::JsonRecords {
                source_binding,
                records_field,
                ..
            } => {
                let Some(raw_source) = raw_config_sources
                    .get(source_binding.as_str())
                    .filter(|source| source.format == "json")
                else {
                    diagnostics.push(Diagnostic::error(
                        "E-SCHEMA-JSON-001",
                        binding.line,
                        &format!(
                            "JSON records promotion references `{source_binding}`, but no matching JSON source is available."
                        ),
                        Some("Bind the payload first with `read json` or `promote json ... as PayloadSchema`, then use `promote json records payload.records as SchemaName`."),
                    ).with_source_span(promotion.source_span));
                    csv_promotions.push(CsvPromotion {
                        binding: binding.name.clone(),
                        binding_span: Some(binding.span),
                        expression_span: Some(binding.expression_span),
                        promote_span: Some(promotion.promote_span),
                        format_span: Some(promotion.format_span),
                        records_span: promotion.records_span,
                        as_span: Some(promotion.as_span),
                        source_format,
                        schema_name,
                        schema_span: Some(promotion.schema_span),
                        source_literal,
                        source_span: Some(promotion.source_span),
                        source_value: String::new(),
                        resolved_path: String::new(),
                        source_hash: None,
                        headers,
                        row_count,
                        missing_columns: Vec::new(),
                        optional_missing_columns: Vec::new(),
                        json_source_binding,
                        json_records_field,
                        line: binding.line,
                    });
                    continue;
                };
                let source_value = raw_source.source_value.clone();
                let resolved_path = raw_source.resolved_path.clone();
                let source_ready = if raw_source.runtime_bound {
                    if let Some(schema) = schema {
                        headers = schema
                            .columns
                            .iter()
                            .map(|column| column.name.clone())
                            .collect();
                    }
                    true
                } else {
                    match read_json_records_header(&resolved_path, records_field) {
                        Ok(json) => {
                            headers = json.headers;
                            row_count = json.row_count;
                            source_hash = Some(json.source_hash);
                            true
                        }
                        Err(error) => {
                            diagnostics.push(
                                Diagnostic::error(
                                    "E-SCHEMA-JSON-001",
                                    binding.line,
                                    &format!(
                                        "Cannot read JSON records source `{source_literal}` from `{source_value}`: {error}."
                                    ),
                                    Some("Check that the JSON path resolves to an array of record objects."),
                                )
                                .with_source_span(promotion.source_span),
                            );
                            false
                        }
                    }
                };
                (source_value, resolved_path, source_ready)
            }
        };

        let missing_columns = source_ready
            .then_some(schema)
            .flatten()
            .map(|schema| {
                schema
                    .columns
                    .iter()
                    .filter(|column| !column.optional)
                    .filter(|column| !headers.iter().any(|header| header == &column.name))
                    .map(|column| column.name.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let optional_missing_columns = source_ready
            .then_some(schema)
            .flatten()
            .map(|schema| {
                schema
                    .columns
                    .iter()
                    .filter(|column| column.optional)
                    .filter(|column| !headers.iter().any(|header| header == &column.name))
                    .map(|column| column.name.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        if !missing_columns.is_empty() {
            let (code, label, help) = if source_format == "json_records" {
                (
                    "E-SCHEMA-JSON-002",
                    "JSON records source",
                    "Add the missing JSON record fields or update the schema.",
                )
            } else {
                (
                    "E-SCHEMA-CSV-002",
                    "CSV source",
                    "Add the missing CSV headers or update the schema.",
                )
            };
            diagnostics.push(
                Diagnostic::error(
                    code,
                    binding.line,
                    &format!(
                        "{label} `{source_literal}` is missing required column(s): {}.",
                        missing_columns.join(", ")
                    ),
                    Some(help),
                )
                .with_source_span(promotion.source_span),
            );
        }

        csv_promotions.push(CsvPromotion {
            binding: binding.name.clone(),
            binding_span: Some(binding.span),
            expression_span: Some(binding.expression_span),
            promote_span: Some(promotion.promote_span),
            format_span: Some(promotion.format_span),
            records_span: promotion.records_span,
            as_span: Some(promotion.as_span),
            source_format,
            schema_name,
            schema_span: Some(promotion.schema_span),
            source_literal,
            source_span: Some(promotion.source_span),
            source_value,
            resolved_path: resolved_path.display().to_string(),
            source_hash,
            headers,
            row_count,
            missing_columns,
            optional_missing_columns,
            json_source_binding,
            json_records_field,
            line: binding.line,
        });
    }

    for item in &program.items {
        let AstItem::FastBinding(binding) = item else {
            continue;
        };
        let Some(promotion) = binding.promotion.as_ref() else {
            continue;
        };
        let Some(format) = config_promotion_format(promotion) else {
            continue;
        };
        let source_literal = promotion.source_expression.clone();
        let schema_name = promotion.schema_name.clone();
        let schema = schemas
            .iter()
            .find(|candidate| candidate.name == schema_name);
        if schema.is_none() {
            diagnostics.push(
                Diagnostic::error(
                    "E-SCHEMA-PROMOTE-001",
                    binding.line,
                    &format!("Config promotion references unknown schema `{schema_name}`."),
                    Some("Define the schema before the `promote json/toml` expression."),
                )
                .with_source_span(promotion.schema_span),
            );
        }

        let raw_source = raw_config_sources
            .get(source_literal.as_str())
            .filter(|source| source.format == format);
        let (source_value, resolved_path) = if let Some(source) = raw_source {
            (source.source_value.clone(), source.resolved_path.clone())
        } else {
            let source_value = match resolve_source_value(&source_literal, arg_values) {
                Ok(value) => value,
                Err(arg_name) => {
                    diagnostics.push(Diagnostic::error(
                        "E-ARGS-CONFIG-001",
                        binding.line,
                        &format!(
                            "Config promotion path references `args.{arg_name}`, but no value is available."
                        ),
                        Some("Provide the field with `--<name> <value>` or add a default in `args { ... }`."),
                    ).with_source_span(promotion.source_span));
                    config_promotions.push(ConfigPromotion {
                        binding: binding.name.clone(),
                        binding_span: Some(binding.span),
                        expression_span: Some(binding.expression_span),
                        promote_span: Some(promotion.promote_span),
                        format_span: Some(promotion.format_span),
                        records_span: promotion.records_span,
                        as_span: Some(promotion.as_span),
                        format,
                        schema_name,
                        schema_span: Some(promotion.schema_span),
                        source_literal,
                        source_span: Some(promotion.source_span),
                        source_value: String::new(),
                        resolved_path: String::new(),
                        source_hash: None,
                        field_count: 0,
                        missing_fields: Vec::new(),
                        unknown_fields: Vec::new(),
                        null_fields: Vec::new(),
                        optional_fields: Vec::new(),
                        optional_missing_fields: Vec::new(),
                        optional_null_fields: Vec::new(),
                        nested_object_fields: Vec::new(),
                        array_fields: Vec::new(),
                        default_fields: Vec::new(),
                        defaulted_fields: Vec::new(),
                        type_mismatches: Vec::new(),
                        status: "missing_arg".to_owned(),
                        line: binding.line,
                    });
                    continue;
                }
            };
            let resolved_path = resolve_source_path(source_base, &source_value);
            (source_value, resolved_path)
        };
        let mut source_hash = None;
        let mut fields = Vec::new();
        let mut status = "validated".to_owned();
        let mut source_ready = true;

        let runtime_bound = raw_source.is_some_and(|source| source.runtime_bound);
        if runtime_bound {
            status = "runtime_pending".to_owned();
        } else {
            match read_config_fields(&format, &resolved_path) {
                Ok(config) => {
                    source_hash = Some(config.source_hash);
                    fields = config.fields;
                }
                Err(error) => {
                    status = "source_error".to_owned();
                    source_ready = false;
                    diagnostics.push(Diagnostic::error(
                        "E-CONFIG-SOURCE-001",
                        binding.line,
                        &format!("Cannot read config source `{source_value}`: {error}."),
                        Some("Check that the path is relative to the .eng source file and is valid UTF-8."),
                    ).with_source_span(promotion.source_span));
                }
            }
        }

        let field_names = fields
            .iter()
            .map(|field| field.name.clone())
            .collect::<Vec<_>>();
        let validation = if runtime_bound || !source_ready {
            ConfigValidation::default()
        } else {
            schema
                .map(|schema| config_schema_validation(schema, &schemas, &fields, ""))
                .unwrap_or_default()
        };
        let ConfigValidation {
            missing_fields,
            unknown_fields,
            null_fields,
            optional_fields,
            optional_missing_fields,
            optional_null_fields,
            nested_object_fields,
            array_fields,
            default_fields,
            defaulted_fields,
            type_mismatches,
        } = validation;

        if !missing_fields.is_empty() {
            status = "invalid".to_owned();
            diagnostics.push(
                Diagnostic::error(
                    "E-CONFIG-MISSING-FIELD",
                    binding.line,
                    &format!(
                        "Config source `{source_literal}` is missing required field(s): {}.",
                        missing_fields.join(", ")
                    ),
                    Some("Add the missing config fields or update the schema."),
                )
                .with_source_span(promotion.source_span),
            );
        }
        if !unknown_fields.is_empty() {
            status = "invalid".to_owned();
            diagnostics.push(
                Diagnostic::error(
                    "E-CONFIG-UNKNOWN-FIELD",
                    binding.line,
                    &format!(
                        "Config source `{source_literal}` has unknown field(s): {}.",
                        unknown_fields.join(", ")
                    ),
                    Some("Remove unknown config fields or declare them in the schema."),
                )
                .with_source_span(promotion.source_span),
            );
        }
        if !null_fields.is_empty() {
            status = "invalid".to_owned();
            diagnostics.push(
                Diagnostic::error(
                    "E-CONFIG-NULL-NOT-OPTIONAL",
                    binding.line,
                    &format!(
                        "Config source `{source_literal}` sets non-optional field(s) to null: {}.",
                        null_fields.join(", ")
                    ),
                    Some("Use a concrete value, or add optional-field support before using null."),
                )
                .with_source_span(promotion.source_span),
            );
        }
        for mismatch in &type_mismatches {
            status = "invalid".to_owned();
            diagnostics.push(
                Diagnostic::error(
                    "E-CONFIG-TYPE-MISMATCH",
                    binding.line,
                    &format!(
                        "Config field `{}` expected `{}` but found `{}`.",
                        mismatch.field, mismatch.expected, mismatch.actual
                    ),
                    Some("Update the config value type or the schema field type."),
                )
                .with_source_span(promotion.source_span),
            );
        }

        config_promotions.push(ConfigPromotion {
            binding: binding.name.clone(),
            binding_span: Some(binding.span),
            expression_span: Some(binding.expression_span),
            promote_span: Some(promotion.promote_span),
            format_span: Some(promotion.format_span),
            records_span: promotion.records_span,
            as_span: Some(promotion.as_span),
            format,
            schema_name,
            schema_span: Some(promotion.schema_span),
            source_literal,
            source_span: Some(promotion.source_span),
            source_value,
            resolved_path: resolved_path.display().to_string(),
            source_hash,
            field_count: field_names.len(),
            missing_fields,
            unknown_fields,
            null_fields,
            optional_fields,
            optional_missing_fields,
            optional_null_fields,
            nested_object_fields,
            array_fields,
            default_fields,
            defaulted_fields,
            type_mismatches,
            status,
            line: binding.line,
        });
    }

    SchemaAnalysis {
        schemas,
        csv_promotions,
        config_promotions,
        diagnostics,
    }
}

fn schema_column_type(type_name: &str) -> (String, bool) {
    let cleaned = clean_schema_type(type_name);
    optional_schema_type(&cleaned).unwrap_or((cleaned, false))
}

fn optional_schema_type(type_name: &str) -> Option<(String, bool)> {
    let trimmed = type_name.trim();
    if let Some(inner) = trimmed
        .strip_prefix("Optional[")
        .and_then(|value| value.strip_suffix(']'))
    {
        return Some((inner.trim().to_owned(), true));
    }
    if let Some(inner) = trimmed.strip_suffix('?') {
        return Some((inner.trim().to_owned(), true));
    }
    None
}

fn clean_schema_type(type_name: &str) -> String {
    type_name
        .split_whitespace()
        .filter(|part| *part != "index")
        .collect::<Vec<_>>()
        .join(" ")
}

fn table_promotion_source(promotion: &PromotionDecl) -> Option<TablePromotionSource> {
    match promotion.kind {
        PromotionKind::Csv => Some(TablePromotionSource::Csv {
            source_literal: strip_string_literal(&promotion.source_expression),
        }),
        PromotionKind::JsonRecords => {
            let source_binding = promotion.source_binding.clone()?;
            let records_field = promotion.records_field.clone()?;
            Some(TablePromotionSource::JsonRecords {
                source_literal: format!("{source_binding}.{records_field}"),
                source_binding,
                records_field,
            })
        }
        PromotionKind::Json | PromotionKind::Toml => None,
    }
}

fn config_promotion_format(promotion: &PromotionDecl) -> Option<String> {
    match promotion.kind {
        PromotionKind::Json => Some("json".to_owned()),
        PromotionKind::Toml => Some("toml".to_owned()),
        PromotionKind::Csv | PromotionKind::JsonRecords => None,
    }
}

fn collect_raw_config_sources(
    program: &crate::parser::ParsedProgram,
    source_base: Option<&Path>,
    arg_values: &[ArgValueInfo],
) -> HashMap<String, RawConfigSource> {
    let mut sources = HashMap::new();
    let response_body_sources = response_body_sources(program, source_base, arg_values);
    for (source_literal, response_source) in &response_body_sources {
        sources.insert(
            source_literal.clone(),
            RawConfigSource {
                format: "json".to_owned(),
                resolved_path: response_source.resolved_path.clone(),
                source_value: source_literal.clone(),
                runtime_bound: response_source.runtime_bound,
            },
        );
    }
    for item in &program.items {
        let AstItem::FastBinding(binding) = item else {
            continue;
        };
        if binding.context != ParseContext::TopLevel {
            continue;
        }
        let Some((format, path_expression)) = read_only_io_expression(&binding.expression) else {
            continue;
        };
        if !matches!(format, "json" | "toml") {
            continue;
        }
        if let Some(resolved_path) = response_body_sources.get(path_expression.trim()) {
            sources.insert(
                binding.name.clone(),
                RawConfigSource {
                    format: format.to_owned(),
                    resolved_path: resolved_path.resolved_path.clone(),
                    source_value: path_expression.trim().to_owned(),
                    runtime_bound: resolved_path.runtime_bound,
                },
            );
            continue;
        }
        let Ok(source_value) = resolve_source_value(path_expression, arg_values) else {
            continue;
        };
        sources.insert(
            binding.name.clone(),
            RawConfigSource {
                format: format.to_owned(),
                resolved_path: resolve_source_path(source_base, &source_value),
                source_value,
                runtime_bound: false,
            },
        );
    }

    for item in &program.items {
        let AstItem::FastBinding(binding) = item else {
            continue;
        };
        if binding.context != ParseContext::TopLevel {
            continue;
        }
        let Some(promotion) = binding.promotion.as_ref() else {
            continue;
        };
        let Some(format) = config_promotion_format(promotion) else {
            continue;
        };
        let source_literal = promotion.source_expression.clone();
        let source = if let Some(source) = sources
            .get(source_literal.as_str())
            .filter(|source| source.format == format)
            .cloned()
        {
            source
        } else {
            let Ok(source_value) = resolve_source_value(&source_literal, arg_values) else {
                continue;
            };
            RawConfigSource {
                format,
                resolved_path: resolve_source_path(source_base, &source_value),
                source_value,
                runtime_bound: false,
            }
        };
        sources.insert(binding.name.clone(), source);
    }

    sources
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResponseBodySource {
    resolved_path: PathBuf,
    runtime_bound: bool,
}

fn response_body_sources(
    program: &crate::parser::ParsedProgram,
    source_base: Option<&Path>,
    arg_values: &[ArgValueInfo],
) -> HashMap<String, ResponseBodySource> {
    let mut sources = HashMap::new();
    for item in &program.items {
        let AstItem::FastBinding(binding) = item else {
            continue;
        };
        if binding.context != ParseContext::TopLevel
            || !crate::net::is_http_request_expression(&binding.expression)
        {
            continue;
        }
        let source = if let Some(offline_response_expression) =
            with_option_any_value(program, binding.line, &["offline_response", "fixture"])
        {
            let Ok(offline_response_value) =
                resolve_source_value(offline_response_expression, arg_values)
            else {
                continue;
            };
            ResponseBodySource {
                resolved_path: resolve_source_path(source_base, &offline_response_value),
                runtime_bound: false,
            }
        } else {
            ResponseBodySource {
                resolved_path: PathBuf::from(format!("runtime:{}.body", binding.name)),
                runtime_bound: true,
            }
        };
        sources.insert(format!("{}.body", binding.name), source.clone());
        sources.insert(format!("{}.text", binding.name), source);
    }

    sources
}

pub(crate) fn response_body_offline_response_sources(
    program: &crate::parser::ParsedProgram,
    source_base: Option<&Path>,
    arg_values: &[ArgValueInfo],
) -> HashMap<String, PathBuf> {
    response_body_sources(program, source_base, arg_values)
        .into_iter()
        .filter_map(|(key, source)| (!source.runtime_bound).then_some((key, source.resolved_path)))
        .collect()
}

fn with_option_any_value<'a>(
    program: &'a crate::parser::ParsedProgram,
    owner_line: usize,
    keys: &[&str],
) -> Option<&'a str> {
    keys.iter().find_map(|key| {
        program.items.iter().find_map(|item| {
            let AstItem::WithOption(option) = item else {
                return None;
            };
            (option.owner_line == Some(owner_line) && option.key == *key)
                .then_some(option.value.as_str())
        })
    })
}

fn resolve_source_value(
    source_literal: &str,
    arg_values: &[ArgValueInfo],
) -> Result<String, String> {
    if let Some(arg_name) = source_literal.strip_prefix("args.") {
        return arg_values
            .iter()
            .find(|arg| arg.name == arg_name)
            .map(|arg| arg.value.clone())
            .ok_or_else(|| arg_name.to_owned());
    }
    if let Some(value) = strip_call_string_arg(source_literal, "file") {
        return Ok(value);
    }
    if let Some(value) = strip_call_string_arg(source_literal, "dir") {
        return Ok(value);
    }
    Ok(strip_string_literal(source_literal))
}

fn strip_call_string_arg(expression: &str, function_name: &str) -> Option<String> {
    let trimmed = expression.trim();
    let prefix = format!("{function_name}(");
    let inner = trimmed.strip_prefix(&prefix)?.strip_suffix(')')?.trim();
    Some(strip_string_literal(inner))
}

fn strip_string_literal(value: &str) -> String {
    let trimmed = value.trim();
    if let Some(inner) = trimmed
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    {
        inner.to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn resolve_csv_path(source_base: Option<&Path>, source_literal: &str) -> PathBuf {
    resolve_source_path(source_base, source_literal)
}

fn resolve_source_path(source_base: Option<&Path>, source_literal: &str) -> PathBuf {
    let path = PathBuf::from(source_literal);
    if path.is_absolute() {
        return path;
    }

    source_base.unwrap_or_else(|| Path::new(".")).join(path)
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ConfigValueKind {
    Null,
    Bool,
    Integer,
    Float,
    String,
    Array,
    Object,
    DateTime,
}

impl ConfigValueKind {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool => "bool",
            Self::Integer => "integer",
            Self::Float => "float",
            Self::String => "string",
            Self::Array => "array",
            Self::Object => "object",
            Self::DateTime => "datetime",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ConfigFieldValue {
    name: String,
    kind: ConfigValueKind,
    fields: Vec<ConfigFieldValue>,
    items: Vec<ConfigItemValue>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ConfigItemValue {
    kind: ConfigValueKind,
    fields: Vec<ConfigFieldValue>,
    items: Vec<ConfigItemValue>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct ConfigValidation {
    missing_fields: Vec<String>,
    unknown_fields: Vec<String>,
    null_fields: Vec<String>,
    optional_fields: Vec<String>,
    optional_missing_fields: Vec<String>,
    optional_null_fields: Vec<String>,
    nested_object_fields: Vec<String>,
    array_fields: Vec<String>,
    default_fields: Vec<String>,
    defaulted_fields: Vec<String>,
    type_mismatches: Vec<ConfigTypeMismatch>,
}

struct ConfigRead {
    fields: Vec<ConfigFieldValue>,
    source_hash: String,
}

fn read_config_fields(format: &str, path: &Path) -> std::io::Result<ConfigRead> {
    let text = fs::read_to_string(path)?;
    let fields = match format {
        "json" => json_config_fields(&text).map_err(invalid_config_data)?,
        "toml" => toml_config_fields(&text).map_err(invalid_config_data)?,
        _ => Vec::new(),
    };
    Ok(ConfigRead {
        fields,
        source_hash: hash_text(&text),
    })
}

fn invalid_config_data(message: String) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message)
}

fn json_config_fields(source: &str) -> Result<Vec<ConfigFieldValue>, String> {
    let value = serde_json::from_str::<JsonValue>(source).map_err(|error| error.to_string())?;
    let Some(object) = value.as_object() else {
        return Err("root value must be an object".to_owned());
    };
    Ok(object
        .iter()
        .map(|(name, value)| ConfigFieldValue {
            name: name.clone(),
            kind: json_value_kind(value),
            fields: json_config_child_fields(value),
            items: json_config_child_items(value),
        })
        .collect())
}

fn toml_config_fields(source: &str) -> Result<Vec<ConfigFieldValue>, String> {
    let value = source
        .parse::<TomlValue>()
        .map_err(|error| error.to_string())?;
    let Some(table) = value.as_table() else {
        return Err("root value must be a table".to_owned());
    };
    Ok(table
        .iter()
        .map(|(name, value)| ConfigFieldValue {
            name: name.clone(),
            kind: toml_value_kind(value),
            fields: toml_config_child_fields(value),
            items: toml_config_child_items(value),
        })
        .collect())
}

fn json_config_child_fields(value: &JsonValue) -> Vec<ConfigFieldValue> {
    let Some(object) = value.as_object() else {
        return Vec::new();
    };
    object
        .iter()
        .map(|(name, value)| ConfigFieldValue {
            name: name.clone(),
            kind: json_value_kind(value),
            fields: json_config_child_fields(value),
            items: json_config_child_items(value),
        })
        .collect()
}

fn toml_config_child_fields(value: &TomlValue) -> Vec<ConfigFieldValue> {
    let Some(table) = value.as_table() else {
        return Vec::new();
    };
    table
        .iter()
        .map(|(name, value)| ConfigFieldValue {
            name: name.clone(),
            kind: toml_value_kind(value),
            fields: toml_config_child_fields(value),
            items: toml_config_child_items(value),
        })
        .collect()
}

fn json_config_child_items(value: &JsonValue) -> Vec<ConfigItemValue> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .map(|value| ConfigItemValue {
            kind: json_value_kind(value),
            fields: json_config_child_fields(value),
            items: json_config_child_items(value),
        })
        .collect()
}

fn toml_config_child_items(value: &TomlValue) -> Vec<ConfigItemValue> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .map(|value| ConfigItemValue {
            kind: toml_value_kind(value),
            fields: toml_config_child_fields(value),
            items: toml_config_child_items(value),
        })
        .collect()
}

fn json_value_kind(value: &JsonValue) -> ConfigValueKind {
    match value {
        JsonValue::Null => ConfigValueKind::Null,
        JsonValue::Bool(_) => ConfigValueKind::Bool,
        JsonValue::Number(number) if number.is_i64() || number.is_u64() => ConfigValueKind::Integer,
        JsonValue::Number(_) => ConfigValueKind::Float,
        JsonValue::String(_) => ConfigValueKind::String,
        JsonValue::Array(_) => ConfigValueKind::Array,
        JsonValue::Object(_) => ConfigValueKind::Object,
    }
}

fn toml_value_kind(value: &TomlValue) -> ConfigValueKind {
    match value {
        TomlValue::String(_) => ConfigValueKind::String,
        TomlValue::Integer(_) => ConfigValueKind::Integer,
        TomlValue::Float(_) => ConfigValueKind::Float,
        TomlValue::Boolean(_) => ConfigValueKind::Bool,
        TomlValue::Datetime(_) => ConfigValueKind::DateTime,
        TomlValue::Array(_) => ConfigValueKind::Array,
        TomlValue::Table(_) => ConfigValueKind::Object,
    }
}

fn config_schema_validation(
    schema: &SchemaInfo,
    schemas: &[SchemaInfo],
    fields: &[ConfigFieldValue],
    prefix: &str,
) -> ConfigValidation {
    let mut validation = ConfigValidation::default();

    for field in fields {
        if !schema
            .columns
            .iter()
            .any(|column| column.name == field.name)
        {
            validation
                .unknown_fields
                .push(config_field_path(prefix, &field.name));
        }
    }

    for column in &schema.columns {
        let field_path = config_field_path(prefix, &column.name);
        if column.default_value.is_some() {
            validation.default_fields.push(field_path.clone());
        }
        if column.optional {
            validation.optional_fields.push(field_path.clone());
        }
        let Some(field) = fields.iter().find(|field| field.name == column.name) else {
            if let Some(default_value) = &column.default_value {
                validation.defaulted_fields.push(field_path.clone());
                if let Some(default_kind) = config_default_value_kind(default_value) {
                    validation.extend(config_default_value_validation(
                        schemas,
                        &column.type_name,
                        &field_path,
                        &default_kind,
                    ));
                }
                continue;
            }
            if column.optional {
                validation.optional_missing_fields.push(field_path);
            } else {
                validation.missing_fields.push(field_path);
            }
            continue;
        };
        if field.kind == ConfigValueKind::Null {
            if column.optional {
                validation.optional_null_fields.push(field_path);
            } else {
                validation.null_fields.push(field_path);
            }
            continue;
        }
        if let Some(element_type) = config_array_element_type(&column.type_name) {
            if field.kind == ConfigValueKind::Array {
                validation.array_fields.push(field_path.clone());
                validation.extend(config_array_validation(
                    schemas,
                    &field.items,
                    &element_type,
                    &field_path,
                ));
            } else {
                validation.type_mismatches.push(ConfigTypeMismatch {
                    field: field_path,
                    expected: column.type_name.clone(),
                    actual: field.kind.as_str().to_owned(),
                });
            }
            continue;
        }
        if let Some(nested_schema) = schemas
            .iter()
            .find(|candidate| candidate.name == column.type_name)
        {
            if field.kind == ConfigValueKind::Object {
                validation.nested_object_fields.push(field_path.clone());
                validation.extend(config_schema_validation(
                    nested_schema,
                    schemas,
                    &field.fields,
                    &field_path,
                ));
            } else {
                validation.type_mismatches.push(ConfigTypeMismatch {
                    field: field_path,
                    expected: column.type_name.clone(),
                    actual: field.kind.as_str().to_owned(),
                });
            }
            continue;
        }
        if config_value_matches_schema_type(&column.type_name, &field.kind) {
            continue;
        }
        validation.type_mismatches.push(ConfigTypeMismatch {
            field: field_path,
            expected: column.type_name.clone(),
            actual: field.kind.as_str().to_owned(),
        });
    }

    validation
}

impl ConfigValidation {
    fn extend(&mut self, other: ConfigValidation) {
        self.missing_fields.extend(other.missing_fields);
        self.unknown_fields.extend(other.unknown_fields);
        self.null_fields.extend(other.null_fields);
        self.optional_fields.extend(other.optional_fields);
        self.optional_missing_fields
            .extend(other.optional_missing_fields);
        self.optional_null_fields.extend(other.optional_null_fields);
        self.nested_object_fields.extend(other.nested_object_fields);
        self.array_fields.extend(other.array_fields);
        self.default_fields.extend(other.default_fields);
        self.defaulted_fields.extend(other.defaulted_fields);
        self.type_mismatches.extend(other.type_mismatches);
    }
}

fn config_field_path(prefix: &str, field: &str) -> String {
    if prefix.is_empty() {
        field.to_owned()
    } else {
        format!("{prefix}.{field}")
    }
}

fn config_array_element_type(type_name: &str) -> Option<String> {
    let trimmed = type_name.trim();
    for prefix in ["Array[", "List["] {
        if let Some(inner) = trimmed
            .strip_prefix(prefix)
            .and_then(|value| value.strip_suffix(']'))
        {
            return Some(inner.trim().to_owned());
        }
    }
    trimmed
        .strip_suffix("[]")
        .map(|inner| inner.trim().to_owned())
        .filter(|inner| !inner.is_empty())
}

fn config_array_validation(
    schemas: &[SchemaInfo],
    items: &[ConfigItemValue],
    element_type: &str,
    prefix: &str,
) -> ConfigValidation {
    let mut validation = ConfigValidation::default();
    let (element_type, element_optional) =
        optional_schema_type(element_type).unwrap_or((element_type.trim().to_owned(), false));

    for (index, item) in items.iter().enumerate() {
        let item_path = format!("{prefix}[{index}]");
        if item.kind == ConfigValueKind::Null {
            if element_optional {
                validation.optional_null_fields.push(item_path);
            } else {
                validation.type_mismatches.push(ConfigTypeMismatch {
                    field: item_path,
                    expected: element_type.clone(),
                    actual: item.kind.as_str().to_owned(),
                });
            }
            continue;
        }
        if let Some(nested_element_type) = config_array_element_type(&element_type) {
            if item.kind == ConfigValueKind::Array {
                validation.array_fields.push(item_path.clone());
                validation.extend(config_array_validation(
                    schemas,
                    &item.items,
                    &nested_element_type,
                    &item_path,
                ));
            } else {
                validation.type_mismatches.push(ConfigTypeMismatch {
                    field: item_path,
                    expected: element_type.clone(),
                    actual: item.kind.as_str().to_owned(),
                });
            }
            continue;
        }
        if let Some(nested_schema) = schemas
            .iter()
            .find(|candidate| candidate.name == element_type)
        {
            if item.kind == ConfigValueKind::Object {
                validation.nested_object_fields.push(item_path.clone());
                validation.extend(config_schema_validation(
                    nested_schema,
                    schemas,
                    &item.fields,
                    &item_path,
                ));
            } else {
                validation.type_mismatches.push(ConfigTypeMismatch {
                    field: item_path,
                    expected: element_type.clone(),
                    actual: item.kind.as_str().to_owned(),
                });
            }
            continue;
        }
        if config_value_matches_schema_type(&element_type, &item.kind) {
            continue;
        }
        validation.type_mismatches.push(ConfigTypeMismatch {
            field: item_path,
            expected: element_type.clone(),
            actual: item.kind.as_str().to_owned(),
        });
    }

    validation
}

fn config_default_value_kind(default_value: &str) -> Option<ConfigValueKind> {
    let trimmed = default_value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed == "null" {
        return Some(ConfigValueKind::Null);
    }
    if matches!(trimmed, "true" | "false") {
        return Some(ConfigValueKind::Bool);
    }
    if trimmed.starts_with('"') && trimmed.ends_with('"') {
        return Some(ConfigValueKind::String);
    }
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        return Some(ConfigValueKind::Array);
    }
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        return Some(ConfigValueKind::Object);
    }
    if strip_call_string_arg(trimmed, "file")
        .or_else(|| strip_call_string_arg(trimmed, "dir"))
        .or_else(|| strip_call_string_arg(trimmed, "url"))
        .is_some()
    {
        return Some(ConfigValueKind::String);
    }
    let first_token = trimmed.split_whitespace().next().unwrap_or(trimmed);
    if first_token.parse::<i64>().is_ok() {
        return Some(ConfigValueKind::Integer);
    }
    if first_token.parse::<f64>().is_ok() {
        return Some(ConfigValueKind::Float);
    }
    None
}

fn config_default_value_validation(
    schemas: &[SchemaInfo],
    type_name: &str,
    field_path: &str,
    default_kind: &ConfigValueKind,
) -> ConfigValidation {
    let mut validation = ConfigValidation::default();
    if let Some(_element_type) = config_array_element_type(type_name) {
        if *default_kind == ConfigValueKind::Array {
            validation.array_fields.push(field_path.to_owned());
        } else {
            validation.type_mismatches.push(ConfigTypeMismatch {
                field: field_path.to_owned(),
                expected: type_name.to_owned(),
                actual: default_kind.as_str().to_owned(),
            });
        }
        return validation;
    }
    if schemas.iter().any(|candidate| candidate.name == type_name) {
        if *default_kind == ConfigValueKind::Object {
            validation.nested_object_fields.push(field_path.to_owned());
        } else {
            validation.type_mismatches.push(ConfigTypeMismatch {
                field: field_path.to_owned(),
                expected: type_name.to_owned(),
                actual: default_kind.as_str().to_owned(),
            });
        }
        return validation;
    }
    if !config_value_matches_schema_type(type_name, default_kind) {
        validation.type_mismatches.push(ConfigTypeMismatch {
            field: field_path.to_owned(),
            expected: type_name.to_owned(),
            actual: default_kind.as_str().to_owned(),
        });
    }
    validation
}

fn config_value_matches_schema_type(type_name: &str, kind: &ConfigValueKind) -> bool {
    if config_array_element_type(type_name).is_some() {
        return *kind == ConfigValueKind::Array;
    }
    if let Some(inner_type) = crate::semantic::secret_type_inner(type_name) {
        return config_value_matches_schema_type(inner_type, kind);
    }
    match type_name.to_ascii_lowercase().as_str() {
        "string" | "path" | "filepath" | "csvfile" | "jsonfile" | "tomlfile" | "textfile"
        | "reportfile" | "plotfile" | "directorypath" => *kind == ConfigValueKind::String,
        "bool" | "boolean" => *kind == ConfigValueKind::Bool,
        "int" | "integer" | "count" => *kind == ConfigValueKind::Integer,
        "float" | "number" | "dimensionlessnumber" | "ratio" => {
            matches!(kind, ConfigValueKind::Integer | ConfigValueKind::Float)
        }
        "datetime" => matches!(kind, ConfigValueKind::String | ConfigValueKind::DateTime),
        _ => true,
    }
}

struct CsvRead {
    headers: Vec<String>,
    row_count: usize,
    source_hash: String,
}

struct JsonRecordsRead {
    headers: Vec<String>,
    row_count: usize,
    source_hash: String,
}

fn read_csv_header(path: &Path) -> std::io::Result<CsvRead> {
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines();
    let headers = lines
        .next()
        .unwrap_or("")
        .split(',')
        .map(|header| header.trim().to_owned())
        .filter(|header| !header.is_empty())
        .collect::<Vec<_>>();
    let row_count = lines.filter(|line| !line.trim().is_empty()).count();

    Ok(CsvRead {
        headers,
        row_count,
        source_hash: hash_text(&text),
    })
}

fn read_json_records_header(path: &Path, records_field: &str) -> std::io::Result<JsonRecordsRead> {
    let text = fs::read_to_string(path)?;
    let value = serde_json::from_str::<JsonValue>(&text)
        .map_err(|error| invalid_config_data(error.to_string()))?;
    let records = json_records_array(&value, records_field)
        .ok_or_else(|| invalid_config_data(format!("field `{records_field}` must be an array")))?;
    let mut headers = Vec::new();
    for record in records {
        let Some(object) = record.as_object() else {
            continue;
        };
        for key in object.keys() {
            if !headers.iter().any(|header| header == key) {
                headers.push(key.clone());
            }
        }
    }
    Ok(JsonRecordsRead {
        headers,
        row_count: records.len(),
        source_hash: hash_text(&text),
    })
}

fn json_records_array<'a>(value: &'a JsonValue, records_field: &str) -> Option<&'a Vec<JsonValue>> {
    let mut current = value;
    for segment in records_field
        .split('.')
        .filter(|segment| !segment.is_empty())
    {
        current = current.get(segment)?;
    }
    current.as_array()
}

fn hash_text(source: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in source.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}
