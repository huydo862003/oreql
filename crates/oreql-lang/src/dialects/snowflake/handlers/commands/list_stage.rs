use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `LIST @stage_path [PATTERN = 'regex']`
pub fn parse_snowflake_list_stage(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordList));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // LIST
  // eat remaining tokens (At @stage, optional PATTERN = ...)
  while !context.is_at_statement_end::<SnowflakeDialect>() {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  context.builder.finish_node(ListStatement);
}
