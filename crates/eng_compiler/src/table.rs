use std::ops::Range;

use crate::ast::{AstItem, FastBinding};
use crate::parser::ParsedProgram;
use crate::quantities::parse_numeric_literal;
use crate::semantic::{unit_compatible_with_quantity, SemanticProgram};
use crate::{
    format_gregorian_date, parse_gregorian_date, parse_zoned_datetime_seconds, Diagnostic,
    GregorianDateError, SchemaColumn, SourceSpan,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TablePredicatePlan {
    Any(Vec<TablePredicatePlan>),
    All(Vec<TablePredicatePlan>),
    Not(Box<TablePredicatePlan>),
    Comparison {
        column: String,
        operator: String,
        value: Option<String>,
    },
    BooleanColumn {
        column: String,
    },
    Literal(bool),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TablePredicateInfo {
    pub expression: String,
    pub column: Option<String>,
    pub operator: String,
    pub value: Option<String>,
    pub plan: Option<TablePredicatePlan>,
    pub status: String,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableJoinKeyInfo {
    pub expression: String,
    pub left_table: String,
    pub left_column: String,
    pub right_table: String,
    pub right_column: String,
    pub status: String,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableColumnInfo {
    pub name: String,
    pub status: String,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableSortKeyInfo {
    pub column: String,
    pub direction: String,
    pub status: String,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableDerivedColumnInfo {
    pub name: String,
    pub expression: String,
    pub source_columns: Vec<String>,
    pub status: String,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableTransformInfo {
    pub binding: String,
    pub binding_span: SourceSpan,
    pub operation: String,
    pub source_table: String,
    pub secondary_table: Option<String>,
    pub schema_name: Option<String>,
    pub selected_columns: Vec<TableColumnInfo>,
    pub sort_keys: Vec<TableSortKeyInfo>,
    pub derived_columns: Vec<TableDerivedColumnInfo>,
    pub predicates: Vec<TablePredicateInfo>,
    pub join_keys: Vec<TableJoinKeyInfo>,
    pub status: String,
    pub line: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TableAnalysis {
    pub transforms: Vec<TableTransformInfo>,
    pub diagnostics: Vec<Diagnostic>,
}

pub(crate) fn materialized_table_transform_operation(quantity_kind: &str) -> Option<&str> {
    match quantity_kind {
        "TableTransform[Filter]" => Some("Filter"),
        "TableTransform[Select]" => Some("Select"),
        "TableTransform[Sort]" => Some("Sort"),
        "TableTransform[Derive]" => Some("Derive"),
        "TableTransform[Join]" => Some("Join"),
        _ => None,
    }
}

pub(crate) fn is_materialized_table_quantity_kind(quantity_kind: &str) -> bool {
    quantity_kind
        .strip_prefix("Table[")
        .and_then(|value| value.strip_suffix(']'))
        .is_some_and(|value| !value.is_empty())
        || materialized_table_transform_operation(quantity_kind).is_some()
}

pub fn analyze_table_transforms(
    parsed: &ParsedProgram,
    program: &SemanticProgram,
) -> TableAnalysis {
    let mut analysis = TableAnalysis::default();
    for item in &parsed.items {
        let AstItem::FastBinding(binding) = item else {
            continue;
        };
        if let Some(source_table) = parse_filter_expression(&binding.expression) {
            let predicates = predicates_for_owner(
                parsed,
                program,
                &analysis.transforms,
                binding.line,
                &source_table,
                &mut analysis.diagnostics,
            );
            analysis.transforms.push(TableTransformInfo {
                binding: binding.name.clone(),
                binding_span: binding.span,
                operation: "filter".to_owned(),
                schema_name: schema_name_for_source(program, &analysis.transforms, &source_table),
                source_table,
                secondary_table: None,
                selected_columns: Vec::new(),
                sort_keys: Vec::new(),
                derived_columns: Vec::new(),
                predicates,
                join_keys: Vec::new(),
                status: "declared".to_owned(),
                line: binding.line,
            });
        } else if let Some((source_table, columns)) = parse_select_expression(&binding.expression) {
            let selected_columns = selected_columns_for_transform(
                program,
                &analysis.transforms,
                &source_table,
                columns,
                binding.line,
                &mut analysis.diagnostics,
            );
            let schema_name = schema_name_for_source(program, &analysis.transforms, &source_table);
            analysis.transforms.push(TableTransformInfo {
                binding: binding.name.clone(),
                binding_span: binding.span,
                operation: "select".to_owned(),
                schema_name,
                source_table,
                secondary_table: None,
                selected_columns,
                sort_keys: Vec::new(),
                derived_columns: Vec::new(),
                predicates: Vec::new(),
                join_keys: Vec::new(),
                status: "declared".to_owned(),
                line: binding.line,
            });
        } else if let Some((source_table, keys)) = parse_sort_expression(&binding.expression) {
            let sort_keys = sort_keys_for_transform(
                program,
                &analysis.transforms,
                &source_table,
                keys,
                binding.line,
                &mut analysis.diagnostics,
            );
            let schema_name = schema_name_for_source(program, &analysis.transforms, &source_table);
            analysis.transforms.push(TableTransformInfo {
                binding: binding.name.clone(),
                binding_span: binding.span,
                operation: "sort".to_owned(),
                schema_name,
                source_table,
                secondary_table: None,
                selected_columns: Vec::new(),
                sort_keys,
                derived_columns: Vec::new(),
                predicates: Vec::new(),
                join_keys: Vec::new(),
                status: "declared".to_owned(),
                line: binding.line,
            });
        } else if let Some((source_table, name, expression)) =
            parse_derive_expression(&binding.expression)
        {
            let derived_columns = derived_columns_for_transform(
                program,
                &analysis.transforms,
                &source_table,
                name,
                expression,
                binding.line,
                &mut analysis.diagnostics,
            );
            let schema_name = schema_name_for_source(program, &analysis.transforms, &source_table);
            analysis.transforms.push(TableTransformInfo {
                binding: binding.name.clone(),
                binding_span: binding.span,
                operation: "derive".to_owned(),
                schema_name,
                source_table,
                secondary_table: None,
                selected_columns: Vec::new(),
                sort_keys: Vec::new(),
                derived_columns,
                predicates: Vec::new(),
                join_keys: Vec::new(),
                status: "declared".to_owned(),
                line: binding.line,
            });
        } else if let Some(source_table) = parse_require_one_expression(&binding.expression) {
            let schema_name = schema_name_for_table(program, &source_table).or_else(|| {
                analysis
                    .transforms
                    .iter()
                    .find(|transform| transform.binding == source_table)
                    .and_then(|transform| transform.schema_name.clone())
            });
            analysis.transforms.push(TableTransformInfo {
                binding: binding.name.clone(),
                binding_span: binding.span,
                operation: "require_one".to_owned(),
                schema_name,
                source_table,
                secondary_table: None,
                selected_columns: Vec::new(),
                sort_keys: Vec::new(),
                derived_columns: Vec::new(),
                predicates: Vec::new(),
                join_keys: Vec::new(),
                status: "declared".to_owned(),
                line: binding.line,
            });
        } else if let Some((left_table, right_table)) = parse_join_expression(&binding.expression) {
            let join_keys = join_keys_for_owner(
                parsed,
                program,
                &analysis.transforms,
                binding,
                &left_table,
                &right_table,
                &mut analysis.diagnostics,
            );
            let schema_name = schema_name_for_source(program, &analysis.transforms, &left_table)
                .zip(schema_name_for_source(
                    program,
                    &analysis.transforms,
                    &right_table,
                ))
                .map(|(left, right)| format!("{left}+{right}"));
            analysis.transforms.push(TableTransformInfo {
                binding: binding.name.clone(),
                binding_span: binding.span,
                operation: "join".to_owned(),
                source_table: left_table,
                secondary_table: Some(right_table),
                schema_name,
                selected_columns: Vec::new(),
                sort_keys: Vec::new(),
                derived_columns: Vec::new(),
                predicates: Vec::new(),
                join_keys,
                status: "declared".to_owned(),
                line: binding.line,
            });
        }
    }
    analysis
}

pub fn is_filter_expression(expression: &str) -> bool {
    parse_filter_expression(expression).is_some()
}

pub fn is_require_one_expression(expression: &str) -> bool {
    parse_require_one_expression(expression).is_some()
}

pub fn is_select_expression(expression: &str) -> bool {
    parse_select_expression(expression).is_some()
}

pub fn is_sort_expression(expression: &str) -> bool {
    parse_sort_expression(expression).is_some()
}

pub fn is_derive_expression(expression: &str) -> bool {
    parse_derive_expression(expression).is_some()
}

pub fn is_join_expression(expression: &str) -> bool {
    parse_join_expression(expression).is_some()
}

fn parse_filter_expression(expression: &str) -> Option<String> {
    let source = expression.trim().strip_prefix("filter ")?.trim();
    simple_identifier(source)
}

fn parse_require_one_expression(expression: &str) -> Option<String> {
    let source = expression.trim().strip_prefix("require_one ")?.trim();
    simple_identifier(source)
}

fn parse_select_expression(expression: &str) -> Option<(String, Vec<String>)> {
    let source = expression.trim().strip_prefix("select ")?.trim();
    let (source_table, columns) = source
        .split_once(" columns ")
        .or_else(|| source.split_once(" column "))?;
    Some((simple_identifier(source_table)?, parse_column_list(columns)))
}

fn parse_sort_expression(expression: &str) -> Option<(String, Vec<(String, String)>)> {
    let source = expression.trim().strip_prefix("sort ")?.trim();
    let (source_table, keys) = source.split_once(" by ")?;
    Some((simple_identifier(source_table)?, parse_sort_key_list(keys)))
}

fn parse_derive_expression(expression: &str) -> Option<(String, String, String)> {
    let source = expression.trim().strip_prefix("derive ")?.trim();
    let (source_table, rest) = source
        .split_once(" column ")
        .or_else(|| source.split_once(" columns "))?;
    let (name, expression) = rest.split_once('=')?;
    let name = simple_identifier(name.trim())?;
    let expression = expression.trim();
    if expression.is_empty() {
        return None;
    }
    Some((
        simple_identifier(source_table)?,
        name,
        expression.to_owned(),
    ))
}

fn parse_join_expression(expression: &str) -> Option<(String, String)> {
    let source = expression.trim().strip_prefix("join ")?.trim();
    let (left, right) = source.split_once(" with ")?;
    Some((simple_identifier(left)?, simple_identifier(right)?))
}

fn parse_column_list(columns: &str) -> Vec<String> {
    let trimmed = columns
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_start_matches('{')
        .trim_end_matches('}');
    trimmed
        .split(',')
        .map(str::trim)
        .filter(|column| is_identifier(column))
        .map(str::to_owned)
        .collect()
}

fn parse_sort_key_list(keys: &str) -> Vec<(String, String)> {
    keys.split(',')
        .filter_map(|key| {
            let mut parts = key.split_whitespace();
            let column = parts.next()?;
            if !is_identifier(column) {
                return None;
            }
            let direction = parts
                .next()
                .filter(|value| value.eq_ignore_ascii_case("desc"))
                .map(|_| "desc")
                .unwrap_or("asc");
            Some((column.to_owned(), direction.to_owned()))
        })
        .collect()
}

fn simple_identifier(source: &str) -> Option<String> {
    let value = source.split_whitespace().next()?.trim();
    if is_identifier(value) {
        Some(value.to_owned())
    } else {
        None
    }
}

fn predicates_for_owner(
    parsed: &ParsedProgram,
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    owner_line: usize,
    source_table: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<TablePredicateInfo> {
    parsed
        .items
        .iter()
        .filter_map(|item| match item {
            AstItem::WherePredicate(predicate) if predicate.owner_line == Some(owner_line) => {
                Some(predicate)
            }
            _ => None,
        })
        .map(|predicate| {
            let mut info = parse_predicate(&predicate.expression, predicate.line);
            let Some(plan) = info.plan.clone() else {
                diagnostics.push(table_predicate_unsupported_diagnostic(
                    predicate.line,
                    predicate.span,
                    &predicate.expression,
                    None,
                ));
                return info;
            };
            for column in predicate_plan_columns(&plan) {
                if !source_has_column(program, transforms, source_table, &column) {
                    diagnostics.push(
                        Diagnostic::error(
                            "E-TABLE-UNKNOWN-COLUMN",
                            predicate.line,
                            &format!(
                                "Table `{source_table}` does not have column `{column}` used by filter predicate."
                            ),
                            Some("Use a column declared in the promoted table schema."),
                        )
                        .with_source_span(predicate.span),
                    );
                    info.status = "unknown_column".to_owned();
                }
            }
            let mut validation = PredicateValidationContext {
                program,
                transforms,
                source_table,
                expression: &predicate.expression,
                expression_span: predicate.span,
                value_spans: predicate_comparison_value_ranges(&predicate.expression)
                    .into_iter()
                    .filter_map(|range| predicate_relative_span(predicate.span, range))
                    .collect(),
                next_value_span: 0,
                line: predicate.line,
                diagnostics,
            };
            validate_predicate_type(&plan, &mut info.status, &mut validation);
            info
        })
        .collect()
}

fn selected_columns_for_transform(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    source_table: &str,
    columns: Vec<String>,
    line: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<TableColumnInfo> {
    columns
        .into_iter()
        .map(|column| {
            let mut status = "accepted".to_owned();
            if !source_has_column(program, transforms, source_table, &column) {
                diagnostics.push(Diagnostic::error(
                    "E-TABLE-UNKNOWN-COLUMN",
                    line,
                    &format!("Table `{source_table}` does not have selected column `{column}`."),
                    Some("Use a column declared in the promoted table schema."),
                ));
                status = "unknown_column".to_owned();
            }
            TableColumnInfo {
                name: column,
                status,
                line,
            }
        })
        .collect()
}

fn sort_keys_for_transform(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    source_table: &str,
    keys: Vec<(String, String)>,
    line: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<TableSortKeyInfo> {
    keys.into_iter()
        .map(|(column, direction)| {
            let mut status = "accepted".to_owned();
            if !source_has_column(program, transforms, source_table, &column) {
                diagnostics.push(Diagnostic::error(
                    "E-TABLE-UNKNOWN-COLUMN",
                    line,
                    &format!("Table `{source_table}` does not have sort key column `{column}`."),
                    Some("Use a column declared in the promoted table schema."),
                ));
                status = "unknown_column".to_owned();
            }
            TableSortKeyInfo {
                column,
                direction,
                status,
                line,
            }
        })
        .collect()
}

fn derived_columns_for_transform(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    source_table: &str,
    name: String,
    expression: String,
    line: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<TableDerivedColumnInfo> {
    let source_columns = expression_columns(&expression);
    let mut status = "accepted".to_owned();
    for column in &source_columns {
        if !source_has_column(program, transforms, source_table, column) {
            diagnostics.push(Diagnostic::error(
                "E-TABLE-UNKNOWN-COLUMN",
                line,
                &format!(
                    "Table `{source_table}` does not have source column `{column}` used by derived column `{name}`."
                ),
                Some("Use columns declared in the promoted table schema or prior table transform."),
            ));
            status = "unknown_column".to_owned();
        }
    }
    vec![TableDerivedColumnInfo {
        name,
        expression,
        source_columns,
        status,
        line,
    }]
}

fn join_keys_for_owner(
    parsed: &ParsedProgram,
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    binding: &FastBinding,
    left_table: &str,
    right_table: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<TableJoinKeyInfo> {
    let keys = parsed
        .items
        .iter()
        .filter_map(|item| match item {
            AstItem::OnPredicate(predicate) if predicate.owner_line == Some(binding.line) => {
                Some(predicate)
            }
            _ => None,
        })
        .map(|predicate| {
            let key = parse_join_key(
                &predicate.expression,
                predicate.span,
                predicate.line,
                left_table,
                right_table,
                diagnostics,
            );
            validate_join_key_columns(
                program,
                transforms,
                left_table,
                right_table,
                &key,
                predicate.span,
                diagnostics,
            );
            key
        })
        .collect::<Vec<_>>();

    if keys.is_empty() {
        diagnostics.push(
            Diagnostic::error(
                "E-TABLE-JOIN-KEY-MISMATCH",
                binding.line,
                &format!(
                    "Join `{left_table}` with `{right_table}` requires at least one `on` key."
                ),
                Some("Attach an `on { left.column == right.column }` block to the join."),
            )
            .with_source_span(binding.expression_span),
        );
    }

    keys
}

fn parse_join_key(
    expression: &str,
    expression_span: SourceSpan,
    line: usize,
    left_table: &str,
    right_table: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> TableJoinKeyInfo {
    let invalid = || TableJoinKeyInfo {
        expression: expression.to_owned(),
        left_table: left_table.to_owned(),
        left_column: String::new(),
        right_table: right_table.to_owned(),
        right_column: String::new(),
        status: "invalid_key".to_owned(),
        line,
    };

    let Some((left, right)) = expression.split_once("==") else {
        diagnostics.push(join_key_mismatch_diagnostic(
            line,
            expression_span,
            expression,
            left_table,
            right_table,
        ));
        return invalid();
    };
    let Some((first_table, first_column)) = parse_qualified_column(left.trim()) else {
        diagnostics.push(join_key_mismatch_diagnostic(
            line,
            expression_span,
            expression,
            left_table,
            right_table,
        ));
        return invalid();
    };
    let Some((second_table, second_column)) = parse_qualified_column(right.trim()) else {
        diagnostics.push(join_key_mismatch_diagnostic(
            line,
            expression_span,
            expression,
            left_table,
            right_table,
        ));
        return invalid();
    };

    if first_table == left_table && second_table == right_table {
        TableJoinKeyInfo {
            expression: expression.to_owned(),
            left_table: first_table,
            left_column: first_column,
            right_table: second_table,
            right_column: second_column,
            status: "accepted".to_owned(),
            line,
        }
    } else if first_table == right_table && second_table == left_table {
        TableJoinKeyInfo {
            expression: expression.to_owned(),
            left_table: second_table,
            left_column: second_column,
            right_table: first_table,
            right_column: first_column,
            status: "accepted".to_owned(),
            line,
        }
    } else {
        diagnostics.push(join_key_mismatch_diagnostic(
            line,
            expression_span,
            expression,
            left_table,
            right_table,
        ));
        invalid()
    }
}

fn parse_qualified_column(value: &str) -> Option<(String, String)> {
    let (table, column) = value.split_once('.')?;
    let table = table.trim();
    let column = column.trim();
    if is_identifier(table) && is_identifier(column) {
        Some((table.to_owned(), column.to_owned()))
    } else {
        None
    }
}

fn validate_join_key_columns(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    left_table: &str,
    right_table: &str,
    key: &TableJoinKeyInfo,
    expression_span: SourceSpan,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if key.status != "accepted" {
        return;
    }
    let (left_span, right_span) = join_key_operand_spans(&key.expression, expression_span)
        .unwrap_or((expression_span, expression_span));
    let left_column = schema_column_for_source(program, transforms, left_table, &key.left_column);
    if left_column.is_none()
        && !source_has_column(program, transforms, left_table, &key.left_column)
        && schema_name_for_source(program, transforms, left_table).is_some()
    {
        diagnostics.push(
            Diagnostic::error(
                "E-TABLE-UNKNOWN-COLUMN",
                key.line,
                &format!(
                    "Table `{left_table}` does not have join key column `{}`.",
                    key.left_column
                ),
                Some("Use a column declared in the promoted table schema."),
            )
            .with_source_span(left_span),
        );
    }
    let right_column =
        schema_column_for_source(program, transforms, right_table, &key.right_column);
    if right_column.is_none()
        && !source_has_column(program, transforms, right_table, &key.right_column)
        && schema_name_for_source(program, transforms, right_table).is_some()
    {
        diagnostics.push(
            Diagnostic::error(
                "E-TABLE-UNKNOWN-COLUMN",
                key.line,
                &format!(
                    "Table `{right_table}` does not have join key column `{}`.",
                    key.right_column
                ),
                Some("Use a column declared in the promoted table schema."),
            )
            .with_source_span(right_span),
        );
    }
    if let (Some(left_column), Some(right_column)) = (left_column, right_column) {
        if !join_schema_columns_compatible(left_column, right_column) {
            diagnostics.push(
                Diagnostic::error(
                    "E-TABLE-SCHEMA-MISMATCH",
                    key.line,
                    &format!(
                        "Join key `{left_table}.{}` and `{right_table}.{}` have incompatible schema types or units.",
                        key.left_column, key.right_column
                    ),
                    Some(
                        "Use the same schema type. Numeric join keys may use different compatible units and are compared in canonical units.",
                    ),
                )
                .with_source_span(right_span),
            );
        }
    }
}

fn join_schema_columns_compatible(left: &SchemaColumn, right: &SchemaColumn) -> bool {
    if left.type_name != right.type_name {
        return false;
    }
    if matches!(
        left.type_name.as_str(),
        "String" | "Bool" | "Date" | "DateTime"
    ) {
        return left.unit == right.unit;
    }
    left.unit
        .as_deref()
        .is_none_or(|unit| unit_compatible_with_quantity(&left.type_name, unit))
        && right
            .unit
            .as_deref()
            .is_none_or(|unit| unit_compatible_with_quantity(&right.type_name, unit))
}

fn join_key_operand_spans(
    expression: &str,
    expression_span: SourceSpan,
) -> Option<(SourceSpan, SourceSpan)> {
    let operator = expression.find("==")?;
    let left = expression[..operator].trim();
    let right = expression[operator + "==".len()..].trim();
    let left =
        predicate_relative_span(expression_span, predicate_subslice_range(expression, left)?)?;
    let right = predicate_relative_span(
        expression_span,
        predicate_subslice_range(expression, right)?,
    )?;
    Some((left, right))
}

fn join_key_mismatch_diagnostic(
    line: usize,
    source_span: SourceSpan,
    expression: &str,
    left_table: &str,
    right_table: &str,
) -> Diagnostic {
    Diagnostic::error(
        "E-TABLE-JOIN-KEY-MISMATCH",
        line,
        &format!(
            "Join key `{expression}` must compare `{left_table}.<column>` with `{right_table}.<column>`."
        ),
        Some("Use `on { left.column == right.column }` with the tables named in the join."),
    )
    .with_source_span(source_span)
}

fn parse_predicate(expression: &str, line: usize) -> TablePredicateInfo {
    let plan = parse_table_predicate_plan(expression);
    let (column, operator, value) = plan
        .as_ref()
        .map(predicate_plan_summary)
        .unwrap_or_else(|| (None, "unsupported".to_owned(), None));
    TablePredicateInfo {
        expression: expression.to_owned(),
        column,
        operator,
        value,
        status: if plan.is_some() {
            "accepted".to_owned()
        } else {
            "unsupported".to_owned()
        },
        plan,
        line,
    }
}

fn predicate_plan_summary(plan: &TablePredicatePlan) -> (Option<String>, String, Option<String>) {
    match plan {
        TablePredicatePlan::Any(_) => (None, "or".to_owned(), None),
        TablePredicatePlan::All(_) => (None, "and".to_owned(), None),
        TablePredicatePlan::Not(_) => (None, "not".to_owned(), None),
        TablePredicatePlan::Comparison {
            column,
            operator,
            value,
        } => (Some(column.clone()), operator.clone(), value.clone()),
        TablePredicatePlan::BooleanColumn { column } => {
            (Some(column.clone()), "is_true".to_owned(), None)
        }
        TablePredicatePlan::Literal(value) => (None, "literal".to_owned(), Some(value.to_string())),
    }
}

fn parse_table_predicate_plan(expression: &str) -> Option<TablePredicatePlan> {
    let expression = expression.trim();
    if expression.is_empty() || !predicate_delimiters_balanced(expression) {
        return None;
    }
    parse_table_predicate_plan_inner(expression)
}

fn parse_table_predicate_plan_inner(expression: &str) -> Option<TablePredicatePlan> {
    let expression = strip_outer_predicate_parentheses(expression.trim());
    if expression.is_empty() {
        return None;
    }

    let or_parts = split_logical_expression(expression, "or");
    if or_parts.len() > 1 {
        return or_parts
            .into_iter()
            .map(parse_table_predicate_plan_inner)
            .collect::<Option<Vec<_>>>()
            .map(TablePredicatePlan::Any);
    }
    let and_parts = split_logical_expression(expression, "and");
    if and_parts.len() > 1 {
        return and_parts
            .into_iter()
            .map(parse_table_predicate_plan_inner)
            .collect::<Option<Vec<_>>>()
            .map(TablePredicatePlan::All);
    }

    if logical_keyword_at(expression, 0, "not") {
        let operand = expression["not".len()..].trim();
        return Some(TablePredicatePlan::Not(Box::new(
            parse_table_predicate_plan_inner(operand)?,
        )));
    }

    let is_parts = split_logical_expression(expression, "is");
    if is_parts.len() == 2 {
        let column = simple_column(is_parts[0])?;
        let operator = match is_parts[1].to_ascii_lowercase().as_str() {
            "none" => "is_none",
            "not none" => "is_not_none",
            _ => return None,
        };
        return Some(TablePredicatePlan::Comparison {
            column,
            operator: operator.to_owned(),
            value: None,
        });
    }
    if is_parts.len() > 2 {
        return None;
    }

    if let Some((index, operator)) = top_level_predicate_comparison(expression) {
        let column = simple_column(&expression[..index])?;
        let value = expression[index + operator.len()..].trim();
        if value.is_empty()
            || top_level_predicate_comparison(value).is_some()
            || !predicate_value_syntax_supported(value)
        {
            return None;
        }
        return Some(TablePredicatePlan::Comparison {
            column,
            operator: operator.to_owned(),
            value: Some(value.to_owned()),
        });
    }

    match expression.to_ascii_lowercase().as_str() {
        "true" => Some(TablePredicatePlan::Literal(true)),
        "false" => Some(TablePredicatePlan::Literal(false)),
        _ => simple_column(expression).map(|column| TablePredicatePlan::BooleanColumn { column }),
    }
}

fn predicate_comparison_value_ranges(expression: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    collect_predicate_comparison_value_ranges(expression, expression, &mut ranges);
    ranges
}

fn collect_predicate_comparison_value_ranges(
    root: &str,
    expression: &str,
    ranges: &mut Vec<Range<usize>>,
) {
    let expression = strip_outer_predicate_parentheses(expression.trim());
    let or_parts = split_logical_expression(expression, "or");
    if or_parts.len() > 1 {
        for part in or_parts {
            collect_predicate_comparison_value_ranges(root, part, ranges);
        }
        return;
    }
    let and_parts = split_logical_expression(expression, "and");
    if and_parts.len() > 1 {
        for part in and_parts {
            collect_predicate_comparison_value_ranges(root, part, ranges);
        }
        return;
    }
    if logical_keyword_at(expression, 0, "not") {
        collect_predicate_comparison_value_ranges(root, expression["not".len()..].trim(), ranges);
        return;
    }
    if split_logical_expression(expression, "is").len() == 2 {
        return;
    }
    let Some((index, operator)) = top_level_predicate_comparison(expression) else {
        return;
    };
    let value = expression[index + operator.len()..].trim();
    if let Some(range) = predicate_subslice_range(root, value) {
        ranges.push(range);
    }
}

fn predicate_subslice_range(root: &str, subslice: &str) -> Option<Range<usize>> {
    let start = (subslice.as_ptr() as usize).checked_sub(root.as_ptr() as usize)?;
    let end = start.checked_add(subslice.len())?;
    (end <= root.len() && root.is_char_boundary(start) && root.is_char_boundary(end))
        .then_some(start..end)
}

fn predicate_relative_span(parent: SourceSpan, range: Range<usize>) -> Option<SourceSpan> {
    if range.start > range.end {
        return None;
    }
    Some(SourceSpan::new_in_source(
        parent.source_id,
        parent.start.checked_add(range.start)?,
        parent.start.checked_add(range.end)?,
        parent.line,
        parent.column.checked_add(range.start)?,
    ))
}

fn predicate_delimiters_balanced(expression: &str) -> bool {
    let mut delimiters = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    for character in expression.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        if character == '"' {
            in_string = true;
            continue;
        }
        match character {
            '(' | '[' | '{' => delimiters.push(character),
            ')' | ']' | '}' => {
                let expected = match character {
                    ')' => '(',
                    ']' => '[',
                    '}' => '{',
                    _ => unreachable!(),
                };
                if delimiters.pop() != Some(expected) {
                    return false;
                }
            }
            _ => {}
        }
    }
    !in_string && delimiters.is_empty()
}

fn strip_outer_predicate_parentheses(mut expression: &str) -> &str {
    loop {
        let trimmed = expression.trim();
        if !trimmed.starts_with('(')
            || matching_outer_predicate_parenthesis_end(trimmed) != Some(trimmed.len())
        {
            return trimmed;
        }
        expression = &trimmed[1..trimmed.len() - 1];
    }
}

fn matching_outer_predicate_parenthesis_end(expression: &str) -> Option<usize> {
    if !expression.starts_with('(') {
        return None;
    }
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (index, character) in expression.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        if character == '"' {
            in_string = true;
            continue;
        }
        match character {
            '(' => depth += 1,
            ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index + character.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

fn top_level_predicate_comparison(expression: &str) -> Option<(usize, &'static str)> {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for (index, character) in expression.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        if character == '"' {
            in_string = true;
            continue;
        }
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ if depth == 0 => {
                for operator in ["==", "!=", "<=", ">=", "<", ">"] {
                    if expression[index..].starts_with(operator) {
                        return Some((index, operator));
                    }
                }
            }
            _ => {}
        }
    }
    None
}

fn predicate_plan_columns(plan: &TablePredicatePlan) -> Vec<String> {
    let mut columns = Vec::new();
    collect_predicate_plan_columns(plan, &mut columns);
    columns
}

fn collect_predicate_plan_columns(plan: &TablePredicatePlan, columns: &mut Vec<String>) {
    match plan {
        TablePredicatePlan::Any(items) | TablePredicatePlan::All(items) => {
            for item in items {
                collect_predicate_plan_columns(item, columns);
            }
        }
        TablePredicatePlan::Not(inner) => collect_predicate_plan_columns(inner, columns),
        TablePredicatePlan::Comparison { column, .. }
        | TablePredicatePlan::BooleanColumn { column } => {
            if !columns.contains(column) {
                columns.push(column.clone());
            }
        }
        TablePredicatePlan::Literal(_) => {}
    }
}

struct PredicateValidationContext<'a> {
    program: &'a SemanticProgram,
    transforms: &'a [TableTransformInfo],
    source_table: &'a str,
    expression: &'a str,
    expression_span: SourceSpan,
    value_spans: Vec<SourceSpan>,
    next_value_span: usize,
    line: usize,
    diagnostics: &'a mut Vec<Diagnostic>,
}

impl PredicateValidationContext<'_> {
    fn take_value_span(&mut self) -> SourceSpan {
        let span = self
            .value_spans
            .get(self.next_value_span)
            .copied()
            .unwrap_or(self.expression_span);
        self.next_value_span += 1;
        span
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum PredicateValueKind {
    Text,
    Boolean,
    Numeric { unit: Option<String> },
    Argument { type_name: String, unit: String },
    DateConstructor,
    Binding { type_name: String },
    Unsupported,
}

fn validate_predicate_type(
    plan: &TablePredicatePlan,
    status: &mut String,
    context: &mut PredicateValidationContext<'_>,
) {
    match plan {
        TablePredicatePlan::Any(items) | TablePredicatePlan::All(items) => {
            for item in items {
                validate_predicate_type(item, status, context);
            }
        }
        TablePredicatePlan::Not(inner) => validate_predicate_type(inner, status, context),
        TablePredicatePlan::BooleanColumn { column } => {
            let Some(schema_column) = schema_column_for_source(
                context.program,
                context.transforms,
                context.source_table,
                column,
            ) else {
                return;
            };
            if schema_column.type_name != "Bool" {
                context.diagnostics.push(
                    Diagnostic::error(
                        "E-TABLE-PREDICATE-TYPE",
                        context.line,
                        &format!(
                            "Filter predicate `{}` uses column `{column}` as Bool, but its schema type is `{}`.",
                            context.expression,
                            schema_column.type_name
                        ),
                        Some("Compare the column explicitly or use a column declared as Bool."),
                    )
                    .with_source_span(context.expression_span),
                );
                *status = "type_mismatch".to_owned();
            }
        }
        TablePredicatePlan::Comparison {
            column,
            operator,
            value,
        } => {
            let value_span = value
                .as_ref()
                .map(|_| context.take_value_span())
                .unwrap_or(context.expression_span);
            let Some(schema_column) = schema_column_for_source(
                context.program,
                context.transforms,
                context.source_table,
                column,
            ) else {
                return;
            };
            let Some(value) = value.as_deref() else {
                return;
            };
            let value_kind = predicate_value_kind(context.program, value);
            let unsupported_binding = matches!(
                &value_kind,
                PredicateValueKind::Binding { type_name }
                    if !schema_type_is_temporal(&schema_column.type_name)
                        || type_name != "Date"
            );
            if matches!(&value_kind, PredicateValueKind::Unsupported) || unsupported_binding {
                let reason = match &value_kind {
                    PredicateValueKind::Binding { type_name } => Some(format!(
                        "binding `{}` has type `{type_name}`; use a literal or `args.<name>` value here",
                        value.trim()
                    )),
                    _ => Some(format!("value `{}` is not executable", value.trim())),
                };
                context
                    .diagnostics
                    .push(table_predicate_unsupported_diagnostic(
                        context.line,
                        value_span,
                        context.expression,
                        reason.as_deref(),
                    ));
                *status = "unsupported".to_owned();
                return;
            }
            if schema_type_is_temporal(&schema_column.type_name)
                && (matches!(&value_kind, PredicateValueKind::DateConstructor)
                    || matches!(
                        &value_kind,
                        PredicateValueKind::Binding { type_name } if type_name == "Date"
                    ))
            {
                if let Some(error) = resolved_predicate_date_error(context.program, value) {
                    context
                        .diagnostics
                        .push(table_predicate_resolved_date_diagnostic(
                            context.line,
                            value_span,
                            context.expression,
                            value,
                            error,
                        ));
                    *status = "invalid_value".to_owned();
                    return;
                }
            }
            if schema_type_is_temporal(&schema_column.type_name)
                && matches!(value_kind, PredicateValueKind::Text)
            {
                let literal = serde_json::from_str::<String>(value)
                    .expect("Text predicate values are decoded JSON strings");
                if parse_gregorian_date(&literal).is_none()
                    && parse_zoned_datetime_seconds(&literal).is_none()
                {
                    context.diagnostics.push(table_predicate_value_diagnostic(
                        context.line,
                        value_span,
                        context.expression,
                        &literal,
                    ));
                    *status = "invalid_value".to_owned();
                    return;
                }
            }
            let expected =
                predicate_value_expected_type(schema_column, operator, value, &value_kind);
            if let Some(expected) = expected {
                context.diagnostics.push(table_predicate_type_diagnostic(
                    context.line,
                    value_span,
                    context.expression,
                    column,
                    &schema_column.type_name,
                    &expected,
                ));
                *status = "type_mismatch".to_owned();
            }
        }
        TablePredicatePlan::Literal(_) => {}
    }
}

fn predicate_value_syntax_supported(value: &str) -> bool {
    let value = value.trim();
    serde_json::from_str::<String>(value).is_ok()
        || parse_numeric_literal(value).is_some_and(|(number, _)| number.is_finite())
        || matches!(value.to_ascii_lowercase().as_str(), "true" | "false")
        || args_value_name(value).is_some()
        || predicate_value_is_date_constructor(value)
        || simple_column(value).is_some()
}

fn predicate_value_kind(program: &SemanticProgram, value: &str) -> PredicateValueKind {
    let value = value.trim();
    if serde_json::from_str::<String>(value).is_ok() {
        return PredicateValueKind::Text;
    }
    if matches!(value.to_ascii_lowercase().as_str(), "true" | "false") {
        return PredicateValueKind::Boolean;
    }
    if let Some((number, unit)) = parse_numeric_literal(value) {
        return if number.is_finite() {
            PredicateValueKind::Numeric { unit }
        } else {
            PredicateValueKind::Unsupported
        };
    }
    if let Some(name) = args_value_name(value) {
        return program
            .arg_values
            .iter()
            .find(|argument| argument.name == name)
            .map(|argument| PredicateValueKind::Argument {
                type_name: argument.type_name.clone(),
                unit: argument.display_unit.clone(),
            })
            .unwrap_or(PredicateValueKind::Unsupported);
    }
    if predicate_value_is_date_constructor(value) {
        return if program
            .functions
            .iter()
            .any(|function| function.name == "date")
        {
            PredicateValueKind::Unsupported
        } else {
            PredicateValueKind::DateConstructor
        };
    }
    if let Some(name) = simple_column(value) {
        return program
            .typed_bindings
            .iter()
            .rev()
            .find(|binding| binding.is_top_level && binding.name == name)
            .map(|binding| PredicateValueKind::Binding {
                type_name: binding.semantic_type.quantity_kind.clone(),
            })
            .unwrap_or(PredicateValueKind::Unsupported);
    }
    PredicateValueKind::Unsupported
}

fn predicate_value_expected_type(
    column: &SchemaColumn,
    operator: &str,
    value: &str,
    value_kind: &PredicateValueKind,
) -> Option<String> {
    if column.type_name == "Bool" {
        if !matches!(operator, "==" | "!=") {
            return Some("Boolean equality comparison using `==` or `!=`".to_owned());
        }
        let compatible = matches!(value_kind, PredicateValueKind::Boolean)
            || matches!(
                value_kind,
                PredicateValueKind::Argument { type_name, .. } if type_name == "Bool"
            );
        return (!compatible).then(|| "Bool literal or Bool Args value".to_owned());
    }
    if column.type_name == "String" {
        let compatible = matches!(value_kind, PredicateValueKind::Text)
            || matches!(
                value_kind,
                PredicateValueKind::Argument { type_name, .. } if type_name == "String"
            );
        return (!compatible).then(|| "quoted string literal or String Args value".to_owned());
    }
    if schema_type_is_temporal(&column.type_name) {
        let compatible = match value_kind {
            PredicateValueKind::Text => {
                serde_json::from_str::<String>(value)
                    .ok()
                    .is_some_and(|literal| {
                        parse_gregorian_date(&literal).is_some()
                            || parse_zoned_datetime_seconds(&literal).is_some()
                    })
            }
            PredicateValueKind::DateConstructor => true,
            PredicateValueKind::Argument { type_name, .. } => schema_type_is_temporal(type_name),
            PredicateValueKind::Binding { type_name } => type_name == "Date",
            _ => false,
        };
        return (!compatible).then(|| {
            "Date/DateTime literal, `date(year, month, day)`, native Date binding, or temporal Args value".to_owned()
        });
    }

    let compatible = match value_kind {
        PredicateValueKind::Numeric { unit } => unit
            .as_deref()
            .is_none_or(|unit| unit_compatible_with_quantity(&column.type_name, unit)),
        PredicateValueKind::Argument { type_name, unit } => {
            type_name == &column.type_name
                || unit != "unknown" && unit_compatible_with_quantity(&column.type_name, unit)
        }
        _ => false,
    };
    (!compatible).then(|| "finite numeric literal or quantity-compatible Args value".to_owned())
}

fn args_value_name(value: &str) -> Option<&str> {
    let name = value.trim().strip_prefix("args.")?;
    is_identifier(name).then_some(name)
}

fn schema_type_is_temporal(type_name: &str) -> bool {
    matches!(type_name, "Date" | "DateTime")
}

fn predicate_value_is_date_constructor(value: &str) -> bool {
    let value = value.trim();
    let Some(arguments) = value.strip_prefix("date") else {
        return false;
    };
    let arguments = arguments.trim_start();
    arguments.starts_with('(')
        && matching_outer_predicate_parenthesis_end(arguments) == Some(arguments.len())
}

fn resolved_predicate_date_error(
    program: &SemanticProgram,
    value: &str,
) -> Option<GregorianDateError> {
    let (result, resolved_dynamic_input) = resolve_predicate_date_expression(program, value, 0)?;
    if resolved_dynamic_input {
        result.err()
    } else {
        None
    }
}

fn resolve_predicate_date_expression(
    program: &SemanticProgram,
    value: &str,
    depth: usize,
) -> Option<(Result<String, GregorianDateError>, bool)> {
    if depth > program.typed_bindings.len().saturating_add(4) {
        return None;
    }
    let value = value.trim();
    if let Some(arguments) = predicate_date_arguments(value) {
        if arguments.len() != 3 {
            return None;
        }
        let mut resolved = [(0i64, false); 3];
        for (index, argument) in arguments.iter().enumerate() {
            resolved[index] = resolve_predicate_date_integer(program, argument, depth + 1)?;
        }
        return Some((
            format_gregorian_date(resolved[0].0, resolved[1].0, resolved[2].0),
            resolved.iter().any(|(_, dynamic)| *dynamic),
        ));
    }
    let binding = program.typed_bindings.iter().rev().find(|binding| {
        binding.is_top_level
            && binding.name == value
            && binding.semantic_type.quantity_kind == "Date"
    })?;
    let expression =
        predicate_binding_expression(program, &binding.name, binding.line, binding.span.source_id)?;
    let (result, _) = resolve_predicate_date_expression(program, expression, depth + 1)?;
    Some((result, true))
}

fn resolve_predicate_date_integer(
    program: &SemanticProgram,
    value: &str,
    depth: usize,
) -> Option<(i64, bool)> {
    if depth > program.typed_bindings.len().saturating_add(4) {
        return None;
    }
    let value = strip_outer_predicate_parentheses(value.trim());
    if let Ok(value) = value.parse::<i64>() {
        return Some((value, false));
    }
    if let Some(name) = value.strip_prefix("args.") {
        return program
            .arg_values
            .iter()
            .find(|argument| argument.name == name.trim())
            .and_then(|argument| argument.value.parse::<i64>().ok())
            .map(|value| (value, true));
    }
    let binding = program.typed_bindings.iter().rev().find(|binding| {
        binding.is_top_level
            && binding.name == value
            && matches!(
                binding.semantic_type.quantity_kind.as_str(),
                "Int" | "Integer"
            )
    })?;
    let expression =
        predicate_binding_expression(program, &binding.name, binding.line, binding.span.source_id)?;
    resolve_predicate_date_integer(program, expression, depth + 1).map(|(value, _)| (value, true))
}

fn predicate_binding_expression<'a>(
    program: &'a SemanticProgram,
    name: &str,
    line: usize,
    source_id: usize,
) -> Option<&'a str> {
    program
        .consts
        .iter()
        .find(|constant| {
            constant.name == name && constant.line == line && constant.span.source_id == source_id
        })
        .map(|constant| constant.expression.as_str())
        .or_else(|| {
            program
                .hover_hints
                .iter()
                .find(|hover| {
                    hover.name == name && hover.line == line && hover.span.source_id == source_id
                })
                .and_then(|hover| hover.expression.as_deref())
        })
}

fn predicate_date_arguments(value: &str) -> Option<Vec<&str>> {
    let arguments = value.trim().strip_prefix("date")?.trim_start();
    if !arguments.starts_with('(')
        || matching_outer_predicate_parenthesis_end(arguments) != Some(arguments.len())
    {
        return None;
    }
    let inner = &arguments[1..arguments.len() - 1];
    Some(split_predicate_arguments(inner))
}

fn split_predicate_arguments(arguments: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    let mut start = 0usize;
    for (index, character) in arguments.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        if character == '"' {
            in_string = true;
            continue;
        }
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(arguments[start..index].trim());
                start = index + character.len_utf8();
            }
            _ => {}
        }
    }
    let tail = arguments[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn table_predicate_type_diagnostic(
    line: usize,
    source_span: SourceSpan,
    expression: &str,
    column: &str,
    type_name: &str,
    expected: &str,
) -> Diagnostic {
    Diagnostic::error(
        "E-TABLE-PREDICATE-TYPE",
        line,
        &format!(
            "Filter predicate `{expression}` compares column `{column}` of type `{type_name}` with an incompatible value."
        ),
        Some(&format!("Use a {expected} for this table predicate.")),
    )
    .with_source_span(source_span)
}

fn table_predicate_value_diagnostic(
    line: usize,
    source_span: SourceSpan,
    expression: &str,
    value: &str,
) -> Diagnostic {
    Diagnostic::error(
        "E-TABLE-PREDICATE-VALUE",
        line,
        &format!(
            "Filter predicate `{expression}` uses invalid temporal value `{value}`."
        ),
        Some(
            "Use `YYYY-MM-DD`, `YYYY-MM-DDTHH:MM:SSZ`, or `YYYY-MM-DDTHH:MM:SS+HH:MM` with a valid Gregorian date and time zone.",
        ),
    )
    .with_source_span(source_span)
}

fn table_predicate_resolved_date_diagnostic(
    line: usize,
    source_span: SourceSpan,
    expression: &str,
    value: &str,
    error: GregorianDateError,
) -> Diagnostic {
    Diagnostic::error(
        "E-TABLE-PREDICATE-VALUE",
        line,
        &format!(
            "Filter predicate `{expression}` resolves `{}` to an invalid Date: {error}.",
            value.trim()
        ),
        Some("Change the resolved year, month, or day to a valid Gregorian calendar date."),
    )
    .with_source_span(source_span)
}

fn table_predicate_unsupported_diagnostic(
    line: usize,
    source_span: SourceSpan,
    expression: &str,
    reason: Option<&str>,
) -> Diagnostic {
    let message = reason.map_or_else(
        || format!("Filter predicate `{expression}` is not executable."),
        |reason| format!("Filter predicate `{expression}` is not executable: {reason}."),
    );
    Diagnostic::error(
        "E-TABLE-PREDICATE-UNSUPPORTED",
        line,
        &message,
        Some(
            "Use Bool columns or literals, `not`, parentheses, `and`/`or`, typed comparisons, or `is [not] none`.",
        ),
    )
    .with_source_span(source_span)
}

pub(crate) fn expression_columns(expression: &str) -> Vec<String> {
    let mut columns = Vec::new();
    let chars = expression.char_indices().collect::<Vec<_>>();
    let mut index = 0usize;
    while index < chars.len() {
        let (byte_index, character) = chars[index];
        if character.is_ascii_alphabetic() || character == '_' {
            let start = byte_index;
            let mut end = byte_index + character.len_utf8();
            index += 1;
            while index < chars.len() {
                let (next_byte, next_character) = chars[index];
                if !is_identifier_part(next_character) {
                    break;
                }
                end = next_byte + next_character.len_utf8();
                index += 1;
            }
            let identifier = &expression[start..end];
            let next_non_space = expression[end..].chars().find(|next| !next.is_whitespace());
            if !table_expression_keyword(identifier)
                && next_non_space != Some('(')
                && !columns.iter().any(|column| column == identifier)
            {
                columns.push(identifier.to_owned());
            }
            continue;
        }
        index += 1;
    }
    columns
}

fn table_expression_keyword(identifier: &str) -> bool {
    matches!(
        identifier.to_ascii_lowercase().as_str(),
        "and" | "or" | "is" | "not" | "none" | "null" | "true" | "false"
    )
}

fn split_logical_expression<'a>(expression: &'a str, keyword: &str) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    let mut start = 0usize;
    for (index, character) in expression.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        if character == '"' {
            in_string = true;
            continue;
        }
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ if depth == 0 && logical_keyword_at(expression, index, keyword) => {
                parts.push(expression[start..index].trim());
                start = index + keyword.len();
            }
            _ => {}
        }
    }
    let tail = expression[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn logical_keyword_at(expression: &str, index: usize, keyword: &str) -> bool {
    let Some(slice) = expression.get(index..index + keyword.len()) else {
        return false;
    };
    if !slice.eq_ignore_ascii_case(keyword) {
        return false;
    }
    let before = expression[..index].chars().next_back();
    let after = expression[index + keyword.len()..].chars().next();
    before.is_none_or(|character| !is_identifier_part(character))
        && after.is_none_or(|character| !is_identifier_part(character))
}

fn simple_column(value: &str) -> Option<String> {
    let trimmed = value.trim();
    is_identifier(trimmed).then(|| trimmed.to_owned())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct JoinedColumnOrigin {
    output_name: String,
    source_table: String,
    source_column: String,
}

fn joined_output_columns(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    transform: &TableTransformInfo,
) -> Vec<JoinedColumnOrigin> {
    let Some(right_table) = transform.secondary_table.as_deref() else {
        return Vec::new();
    };
    let left_columns = source_column_names(program, transforms, &transform.source_table);
    let right_columns = source_column_names(program, transforms, right_table);
    let mut used = Vec::new();
    let mut output = Vec::new();
    for column in left_columns {
        if used.iter().any(|name| name == &column) {
            continue;
        }
        used.push(column.clone());
        output.push(JoinedColumnOrigin {
            output_name: column.clone(),
            source_table: transform.source_table.clone(),
            source_column: column,
        });
    }
    for column in right_columns {
        if transform.join_keys.iter().any(|key| {
            key.status == "accepted" && key.left_column == column && key.right_column == column
        }) {
            continue;
        }
        let base = if used.iter().any(|name| name == &column) {
            format!("{right_table}_{column}")
        } else {
            column.clone()
        };
        let output_name = unique_join_output_name(&base, &used);
        used.push(output_name.clone());
        output.push(JoinedColumnOrigin {
            output_name,
            source_table: right_table.to_owned(),
            source_column: column,
        });
    }
    output
}

fn unique_join_output_name(base: &str, used: &[String]) -> String {
    if !used.iter().any(|name| name == base) {
        return base.to_owned();
    }
    for suffix in 2usize.. {
        let candidate = format!("{base}_{suffix}");
        if !used.iter().any(|name| name == &candidate) {
            return candidate;
        }
    }
    unreachable!("an unused numeric join-column suffix always exists")
}

fn source_column_names(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    table: &str,
) -> Vec<String> {
    if let Some(index) = transforms
        .iter()
        .position(|transform| transform.binding == table)
    {
        let transform = &transforms[index];
        let prior = &transforms[..index];
        return match transform.operation.as_str() {
            "select" if !transform.selected_columns.is_empty() => transform
                .selected_columns
                .iter()
                .filter(|column| column.status == "accepted")
                .map(|column| column.name.clone())
                .collect(),
            "derive" => {
                let mut columns = source_column_names(program, prior, &transform.source_table);
                for derived in transform
                    .derived_columns
                    .iter()
                    .filter(|column| column.status == "accepted")
                {
                    if !columns.iter().any(|column| column == &derived.name) {
                        columns.push(derived.name.clone());
                    }
                }
                columns
            }
            "join" => joined_output_columns(program, prior, transform)
                .into_iter()
                .map(|column| column.output_name)
                .collect(),
            _ => source_column_names(program, prior, &transform.source_table),
        };
    }

    let Some(promotion) = program
        .csv_promotions
        .iter()
        .find(|promotion| promotion.binding == table)
    else {
        return Vec::new();
    };
    program
        .schemas
        .iter()
        .find(|schema| schema.name == promotion.schema_name)
        .map(|schema| {
            schema
                .columns
                .iter()
                .filter(|column| {
                    !optional_column_missing_from_source(program, transforms, table, column)
                })
                .map(|column| column.name.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn source_has_column(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    table: &str,
    column: &str,
) -> bool {
    if let Some(index) = transforms
        .iter()
        .position(|transform| transform.binding == table)
    {
        let transform = &transforms[index];
        let prior = &transforms[..index];
        if transform.operation == "select" && !transform.selected_columns.is_empty() {
            return transform
                .selected_columns
                .iter()
                .any(|selected| selected.status == "accepted" && selected.name == column);
        }
        if transform
            .derived_columns
            .iter()
            .any(|derived| derived.status == "accepted" && derived.name == column)
        {
            return true;
        }
        if transform.operation == "join" {
            let columns = joined_output_columns(program, prior, transform);
            return columns
                .iter()
                .any(|candidate| candidate.output_name == column)
                || columns.is_empty() && transform.schema_name.is_none();
        }
    }
    schema_column_for_source(program, transforms, table, column).is_some()
        || schema_name_for_source(program, transforms, table).is_none()
}

fn schema_name_for_table(program: &SemanticProgram, table: &str) -> Option<String> {
    program
        .csv_promotions
        .iter()
        .find(|promotion| promotion.binding == table)
        .map(|promotion| promotion.schema_name.clone())
}

fn schema_name_for_source(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    table: &str,
) -> Option<String> {
    schema_name_for_table(program, table).or_else(|| {
        transforms
            .iter()
            .find(|transform| transform.binding == table)
            .and_then(|transform| transform.schema_name.clone())
    })
}

fn schema_column_for_source<'a>(
    program: &'a SemanticProgram,
    transforms: &[TableTransformInfo],
    table: &str,
    column: &str,
) -> Option<&'a SchemaColumn> {
    if let Some(index) = transforms
        .iter()
        .position(|transform| transform.binding == table)
    {
        let transform = &transforms[index];
        let prior = &transforms[..index];
        if transform.operation == "select"
            && !transform.selected_columns.is_empty()
            && !transform
                .selected_columns
                .iter()
                .any(|selected| selected.status == "accepted" && selected.name == column)
        {
            return None;
        }
        if transform.operation == "join" {
            let origin = joined_output_columns(program, prior, transform)
                .into_iter()
                .find(|candidate| candidate.output_name == column)?;
            return schema_column_for_source(
                program,
                prior,
                &origin.source_table,
                &origin.source_column,
            );
        }
    }
    let schema_name = schema_name_for_source(program, transforms, table)?;
    let column = program
        .schemas
        .iter()
        .find(|schema| schema.name == schema_name)?
        .columns
        .iter()
        .find(|candidate| candidate.name == column)?;
    if optional_column_missing_from_source(program, transforms, table, column) {
        return None;
    }
    Some(column)
}

fn optional_column_missing_from_source(
    program: &SemanticProgram,
    transforms: &[TableTransformInfo],
    table: &str,
    column: &SchemaColumn,
) -> bool {
    if !column.optional {
        return false;
    }
    let base_table = base_table_for_source(transforms, table);
    program
        .csv_promotions
        .iter()
        .find(|promotion| promotion.binding == base_table)
        .is_some_and(|promotion| {
            promotion.source_hash.is_some()
                && promotion
                    .optional_missing_columns
                    .iter()
                    .any(|missing| missing == &column.name)
        })
}

fn base_table_for_source<'a>(transforms: &'a [TableTransformInfo], table: &'a str) -> &'a str {
    let mut current = table;
    let mut seen = Vec::new();
    loop {
        if seen.iter().any(|item| item == &current) {
            return current;
        }
        seen.push(current);
        let Some(transform) = transforms
            .iter()
            .find(|candidate| candidate.binding == current)
        else {
            return current;
        };
        current = &transform.source_table;
    }
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_') && chars.all(is_identifier_part)
}

fn is_identifier_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}
