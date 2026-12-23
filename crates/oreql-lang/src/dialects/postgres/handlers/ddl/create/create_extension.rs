use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse Postgres `CREATE EXTENSION [IF NOT EXISTS] name [WITH] [SCHEMA s]`
pub fn parse_create_extension(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordCreate));
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // CREATE
  context.eat_next_significant_token::<PostgresDialect>(); // EXTENSION
  if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordIf) {
    context.parse_if_not_exists_clause::<PostgresDialect>();
  }
  PostgresDialect::parse_name_reference(context);
  // Optional WITH keyword before options
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordWith);
  // Optional SCHEMA schema_name
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordSchema) {
    PostgresDialect::parse_name_reference(context);
  }
  // Optional CASCADE | RESTRICT
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordCascade);
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordRestrict);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateExtensionStatement);
}
