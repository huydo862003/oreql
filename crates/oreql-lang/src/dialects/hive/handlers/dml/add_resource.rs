use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `ADD JAR|FILE|ARCHIVE 'resource_path'` (wired via statement dispatch)
pub fn parse_add_resource_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ADD
  context.eat_next_significant_token::<HiveDialect>(); // JAR, FILE, or ARCHIVE (identifier token)
  // Quoted path: standard StringLiteral; unquoted path (e.g. /a/b.jar): wrap in UnquotedPath
  if context.next_significant_kind::<HiveDialect>().is_literal_group() {
    HiveDialect::parse_expression(context);
  } else {
    context.builder.start_node();
    HiveDialect::parse_expression(context);
    context
      .builder
      .finish_node(OreqlSyntaxKind::UnquotedPath);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AddResourceStatement);
}

/// [Dispatch handler] Parse `DFS -args...` HDFS shell command (wired via statement dispatch)
pub fn parse_dfs_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordDfs));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // DFS
  HiveDialect::parse_expression(context); // shell arguments (parsed as expression)
  context.builder.finish_node(OreqlSyntaxKind::DfsStatement);
}
