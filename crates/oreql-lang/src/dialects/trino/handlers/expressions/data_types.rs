use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::trino::TrinoDialect;

/// [Dispatch handler] Parse Trino data type parameters:
/// `ROW(name TYPE, ...)` named struct fields and `FUNCTION(T, ...) -> R` function types
pub fn parse_data_type_parameters(context: &mut ParserContext<'_>, type_kind: OreqlSyntaxKind) {
  if type_kind == OreqlSyntaxKind::KeywordRow {
    // ROW(field_name TYPE, ...): parse each item as a ColumnDefinition
    context.builder.start_node();
    context.eat_next_significant_token::<TrinoDialect>(); // (
    if !context.is_at_significant_kind::<TrinoDialect>(OreqlSyntaxKind::RParen) {
      TrinoDialect::parse_struct_type_field(context);
      while context.eat_if::<TrinoDialect>(OreqlSyntaxKind::Comma) {
        TrinoDialect::parse_struct_type_field(context);
      }
    }
    context.expect::<TrinoDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    context
      .builder
      .finish_node(OreqlSyntaxKind::DataTypeParameter);
  } else if type_kind == OreqlSyntaxKind::KeywordFunction {
    // FUNCTION(T, ...): eat type tokens directly (bare keywords in DataTypeParameter)
    context.builder.start_node();
    context.eat_next_significant_token::<TrinoDialect>(); // (
    while !matches!(
      context.next_significant_kind::<TrinoDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      context.eat_next_significant_token::<TrinoDialect>();
    }
    context.expect::<TrinoDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    context
      .builder
      .finish_node(OreqlSyntaxKind::DataTypeParameter);
  } else {
    context.parse_data_type_parameters::<TrinoDialect>(type_kind);
  }
}

/// [Dispatch handler] Parse Trino data types including
/// `INTERVAL YEAR TO MONTH` / `INTERVAL DAY TO SECOND` interval types
pub fn parse_data_type(context: &mut ParserContext<'_>) {
  let config = TrinoDialect::parser_config();
  let is_interval =
    context.next_significant_kind::<TrinoDialect>() == OreqlSyntaxKind::KeywordInterval;
  if is_interval {
    // Build the DataType node manually to include the interval qualifier
    context.builder.start_node();
    context.eat_next_significant_token::<TrinoDialect>(); // INTERVAL
    // Optional unit qualifier: YEAR / MONTH / DAY / HOUR / MINUTE / SECOND
    let unit_kind = context.next_significant_kind::<TrinoDialect>();
    if matches!(
      unit_kind,
      OreqlSyntaxKind::KeywordYear
        | OreqlSyntaxKind::KeywordMonth
        | OreqlSyntaxKind::KeywordDay
        | OreqlSyntaxKind::KeywordHour
        | OreqlSyntaxKind::KeywordMinute
        | OreqlSyntaxKind::KeywordSecond
    ) {
      context.eat_next_significant_token::<TrinoDialect>(); // start unit
      // Optional TO end_unit
      if context.eat_if::<TrinoDialect>(OreqlSyntaxKind::KeywordTo) {
        let end_kind = context.next_significant_kind::<TrinoDialect>();
        if matches!(
          end_kind,
          OreqlSyntaxKind::KeywordYear
            | OreqlSyntaxKind::KeywordMonth
            | OreqlSyntaxKind::KeywordDay
            | OreqlSyntaxKind::KeywordHour
            | OreqlSyntaxKind::KeywordMinute
            | OreqlSyntaxKind::KeywordSecond
        ) {
          context.eat_next_significant_token::<TrinoDialect>(); // end unit
        }
      }
    }
    context.builder.finish_node(OreqlSyntaxKind::DataType);
  } else {
    context.parse_data_type::<TrinoDialect>(&crate::base_dialect::DataTypeConfig {
      data_type_keywords: &config.data_type_keywords,
      nested_type_keywords: &config.nested_type_keywords,
      struct_type_keywords: &config.struct_type_keywords,
      allowed_unquoted: &config.allowed_unquoted_identifier_tokens,
      postfix_modifiers: &config.data_type_postfix_modifiers,
      allow_space_separated_struct_fields: config.allow_space_separated_struct_fields,
    });
  }
}
