use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `DEFINE STREAM name ON TABLE source` (Snowflake DCM declarative form)
pub fn parse_snowflake_define_stream(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordDefine));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // DEFINE
  context.eat_next_significant_token::<SnowflakeDialect>(); // STREAM
  SnowflakeDialect::parse_name_reference(context); // stream name
  while !context.is_at_statement_end::<SnowflakeDialect>() {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  context.builder.finish_node(CreateStreamStatement);
}

/// [Dispatch handler] Parse `DEFINE TASK name [STARTED|SUSPENDED] AS sql` (Snowflake DCM form)
pub fn parse_snowflake_define_task(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordDefine));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // DEFINE
  context.eat_next_significant_token::<SnowflakeDialect>(); // TASK
  SnowflakeDialect::parse_name_reference(context); // task name
  // optional state: STARTED / SUSPENDED
  let next = context.next_significant_kind::<SnowflakeDialect>();
  if next == Identifier || next == KeywordSuspend {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  if context.eat_if::<SnowflakeDialect>(KeywordAs) {
    SnowflakeDialect::parse_statement(context);
  }
  context.builder.finish_node(CreateTaskStatement);
}
