use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;
use crate::dialects::postgres::handlers::commands::parse_parenthesized_options;

/// Parse optional PostgreSQL index operator class (`[schema.]opclass [(param = val, ...)]`)
pub fn parse_create_index_column_opclass(context: &mut ParserContext<'_>) {
  if !context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::Identifier) {
    return;
  }
  let checkpoint = context.builder.checkpoint();
  PostgresDialect::parse_identifier(context);
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::Dot) {
    context.builder.start_node_at(checkpoint);
    PostgresDialect::parse_identifier(context);
    context.builder.finish_node(OreqlSyntaxKind::DotExpression);
  }
  if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::LParen) {
    parse_parenthesized_options(context);
  }
}

/// Parse `TABLESPACE tablespace_name`
pub fn parse_tablespace_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordTablespace)
  );
  context.eat_next_significant_token::<PostgresDialect>(); // TABLESPACE
  PostgresDialect::parse_identifier(context);
}

/// Parse `WITH ORDINALITY` table expression postfix
pub fn parse_with_ordinality_postfix(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordWith));
  context.eat_next_significant_token::<PostgresDialect>(); // WITH
  context.eat_next_significant_token::<PostgresDialect>(); // ORDINALITY
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableOrdinalityExpression);
}
