use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse `CREATE DOMAIN name AS data_type [DEFAULT expr] [NOT NULL | NULL] [CONSTRAINT name] CHECK (expr)`
pub fn parse_create_domain(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordCreate));
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // CREATE
  context.eat_next_significant_token::<PostgresDialect>(); // DOMAIN
  PostgresDialect::parse_name_reference(context);
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordAs) {
    PostgresDialect::parse_data_type(context);
  }
  context.parse_column_constraints::<PostgresDialect>(
    &PostgresDialect::parser_config().column_constraints,
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateDomainStatement);
}
