use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `CREATE [OR REPLACE] PIPE [IF NOT EXISTS] name [properties] AS copy_stmt`
pub fn parse_snowflake_create_pipe(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // CREATE
  if context.eat_if::<SnowflakeDialect>(KeywordOr) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // REPLACE
  }
  context.eat_next_significant_token::<SnowflakeDialect>(); // PIPE
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordIf) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // IF
    context.eat_next_significant_token::<SnowflakeDialect>(); // NOT
    context.eat_next_significant_token::<SnowflakeDialect>(); // EXISTS
  }
  SnowflakeDialect::parse_name_reference(context); // pipe name
  // eat key=value properties before AS
  while !matches!(
    context.next_significant_kind::<SnowflakeDialect>(),
    Eof | Semicolon | CustomStatementDelimiter | KeywordAs
  ) {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  if context.eat_if::<SnowflakeDialect>(KeywordAs) {
    SnowflakeDialect::parse_statement(context); // COPY INTO
  }
  context.builder.finish_node(CreatePipeStatement);
}
