use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `EXECUTE IMMEDIATE sql_string`
///
/// Snowflake executes a SQL string stored in a variable or literal at runtime
/// (wired via top-level statements dispatch as `KeywordExecute, KeywordImmediate`)
pub fn parse_snowflake_execute_immediate(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordExecute));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // EXECUTE
  context.eat_if::<SnowflakeDialect>(KeywordImmediate); // IMMEDIATE
  SnowflakeDialect::parse_expression(context); // sql_string
  context.builder.finish_node(ExecuteImmediateStatement);
}
