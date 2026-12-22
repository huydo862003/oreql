use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `CREATE [OR REPLACE] FILE FORMAT [IF NOT EXISTS] name [properties]`
pub fn parse_snowflake_create_file_format(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // CREATE
  if context.eat_if::<SnowflakeDialect>(KeywordOr) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // REPLACE
  }
  context.eat_next_significant_token::<SnowflakeDialect>(); // FILE
  context.eat_next_significant_token::<SnowflakeDialect>(); // FORMAT
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordIf) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // IF
    context.eat_next_significant_token::<SnowflakeDialect>(); // NOT
    context.eat_next_significant_token::<SnowflakeDialect>(); // EXISTS
  }
  SnowflakeDialect::parse_name_reference(context); // format name
  // eat remaining key[=]value properties
  while !context.is_at_statement_end::<SnowflakeDialect>() {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  context.builder.finish_node(CreateFileFormatStatement);
}
