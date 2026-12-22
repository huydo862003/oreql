use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// Parse standalone DuckDB `PIVOT table ON col USING agg [GROUP BY ...]`
pub fn parse_pivot_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordPivot));
  context.eat_next_significant_token::<DuckdbDialect>(); // PIVOT

  // Table name
  DuckdbDialect::parse_name_reference(context);

  // ON col
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordOn) {
    context.eat_next_significant_token::<DuckdbDialect>(); // ON
    DuckdbDialect::parse_expression(context);
    // Optional IN (values)
    if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordIn) {
      context.eat_next_significant_token::<DuckdbDialect>(); // IN
      context.expect::<DuckdbDialect>(
        OreqlSyntaxKind::LParen,
        OreqlDiagnosticKind::ExpectedToken { expected: "(" },
      );
      DuckdbDialect::parse_expression(context);
      while context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Comma) {
        DuckdbDialect::parse_expression(context);
      }
      context.expect::<DuckdbDialect>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
  }

  // USING agg(col) [AS alias] [, ...]
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordUsing) {
    context.eat_next_significant_token::<DuckdbDialect>(); // USING
    DuckdbDialect::parse_expression(context);
    while context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Comma) {
      DuckdbDialect::parse_expression(context);
    }
  }

  // Optional GROUP BY
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordGroupBy) {
    DuckdbDialect::parse_group_by_clause(context);
  }

  context
    .builder
    .finish_node(OreqlSyntaxKind::SelectStatement);
}

/// Parse standalone DuckDB `UNPIVOT table ON (cols) INTO NAME col VALUE col`
pub fn parse_unpivot_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordUnpivot));
  context.eat_next_significant_token::<DuckdbDialect>(); // UNPIVOT

  DuckdbDialect::parse_name_reference(context);

  // ON (cols)
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordOn) {
    context.eat_next_significant_token::<DuckdbDialect>(); // ON
    DuckdbDialect::parse_expression(context);
    while context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Comma) {
      DuckdbDialect::parse_expression(context);
    }
  }

  // INTO NAME col VALUE col
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordInto) {
    context.eat_next_significant_token::<DuckdbDialect>(); // INTO
    // NAME name_col
    context.eat_next_significant_token::<DuckdbDialect>(); // NAME (identifier)
    DuckdbDialect::parse_identifier(context);
    // VALUE value_col
    context.eat_next_significant_token::<DuckdbDialect>(); // VALUE (identifier)
    DuckdbDialect::parse_identifier(context);
  }

  context
    .builder
    .finish_node(OreqlSyntaxKind::SelectStatement);
}
