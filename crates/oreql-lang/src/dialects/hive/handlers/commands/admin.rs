use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse Hive `DESCRIBE [FORMATTED|EXTENDED] table [col]`
pub fn parse_hive_describe_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // DESCRIBE or DESC
  HiveDialect::parse_describe_prefix_modifier(context);
  HiveDialect::parse_name_reference(context); // table name
  // Hive allows optional column name after table: DESCRIBE t col_name
  if context
    .next_significant_kind::<HiveDialect>()
    .is_can_be_identifier_group()
  {
    HiveDialect::parse_name_reference(context);
  }
  context.builder.finish_node(DescribeStatement);
}

/// [Dispatch handler] Parse Hive `RELOAD FUNCTION`: reload UDF class loaders
pub fn parse_reload_function_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(KeywordReload));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // RELOAD
  context.eat_next_significant_token::<HiveDialect>(); // FUNCTION
  context.builder.finish_node(ReloadStatement);
}
