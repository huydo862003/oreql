use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;
use crate::dialects::postgres::handlers::commands::parse_parenthesized_options;

/* Backbone hook implementations */

/// [Backbone hook] Parse optional PostgreSQL index operator class `[schema.]opclass [(param = val, ...)]`
/// (called from `PostgresDialect::parse_create_index_post_column`)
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

/* Dispatch handlers */

/// [Dispatch handler] Parse `NULLS [NOT] DISTINCT` clause on CREATE INDEX (PostgreSQL 15+)
pub fn parse_nulls_distinct_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordNulls));
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // NULLS
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordNot); // NOT (optional)
  context.eat_next_significant_token::<PostgresDialect>(); // DISTINCT
  context
    .builder
    .finish_node(OreqlSyntaxKind::NullsDistinctClause);
}

/// [Dispatch handler] Parse `TABLESPACE tablespace_name` (wired via `create_index_post_body_clauses`)
pub fn parse_tablespace_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordTablespace)
  );
  context.eat_next_significant_token::<PostgresDialect>(); // TABLESPACE
  PostgresDialect::parse_identifier(context);
}
