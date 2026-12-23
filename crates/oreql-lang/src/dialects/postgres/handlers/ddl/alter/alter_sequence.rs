use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse Postgres `ALTER SEQUENCE ... RESTART [WITH n]`
pub fn parse_postgres_sequence_restart(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<PostgresDialect>(); // RESTART
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordWith) {
    PostgresDialect::parse_expression(context);
  }
}

/// [Dispatch handler] Parse Postgres `ALTER SEQUENCE ... INCREMENT [BY] n`
pub fn parse_postgres_sequence_increment(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<PostgresDialect>(); // INCREMENT
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordBy);
  PostgresDialect::parse_expression(context);
}

/// [Dispatch handler] Parse Postgres `ALTER SEQUENCE ... OWNED BY table.column`
pub fn parse_postgres_sequence_owned_by(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<PostgresDialect>(); // OWNED
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordBy);
  PostgresDialect::parse_name_reference(context);
}

/// [Dispatch handler] Parse Postgres `ALTER SEQUENCE ... OWNER TO role`
pub fn parse_postgres_sequence_owner_to(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<PostgresDialect>(); // OWNER
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordTo);
  PostgresDialect::parse_identifier(context);
}
