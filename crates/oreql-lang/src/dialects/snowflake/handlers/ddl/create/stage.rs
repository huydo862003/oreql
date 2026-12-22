use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `CREATE [OR REPLACE] [TEMPORARY] STAGE [IF NOT EXISTS] name [properties]`
pub fn parse_snowflake_create_stage(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // CREATE
  if context.eat_if::<SnowflakeDialect>(KeywordOr) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // REPLACE
  }
  if context.eat_if::<SnowflakeDialect>(KeywordTemporary) {
    // optional TEMPORARY modifier
  }
  context.eat_next_significant_token::<SnowflakeDialect>(); // STAGE
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordIf) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // IF
    context.eat_next_significant_token::<SnowflakeDialect>(); // NOT
    context.eat_next_significant_token::<SnowflakeDialect>(); // EXISTS
  }
  SnowflakeDialect::parse_name_reference(context); // stage name
  // eat remaining key[=]value properties
  while !context.is_at_statement_end::<SnowflakeDialect>() {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  context.builder.finish_node(CreateStageStatement);
}
