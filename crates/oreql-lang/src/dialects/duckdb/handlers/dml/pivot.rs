use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse standalone DuckDB `PIVOT table ON col USING agg [GROUP BY ...]`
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
