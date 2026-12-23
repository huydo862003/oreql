use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse Postgres `CALLED ON NULL INPUT` function characteristic
pub fn parse_postgres_called_on_null_input(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordCalled));
  context.eat_next_significant_token::<PostgresDialect>(); // CALLED
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordOn) {
    context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordNull);
    context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordInput);
  }
}

/// [Dispatch handler] Parse Postgres `RETURNS NULL ON NULL INPUT` function characteristic
pub fn parse_postgres_returns_null_on_null_input(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordReturns));
  context.eat_next_significant_token::<PostgresDialect>(); // RETURNS
  context.eat_next_significant_token::<PostgresDialect>(); // NULL
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordOn) {
    context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordNull);
    context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordInput);
  }
}
