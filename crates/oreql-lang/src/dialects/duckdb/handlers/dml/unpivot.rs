use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse standalone DuckDB `UNPIVOT table ON (cols) INTO NAME col VALUE col`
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

  // INTO NAME name_col VALUE value_col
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
