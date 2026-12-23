use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse `FLUSH TABLES|PRIVILEGES|...` (wired via statement dispatch)
pub fn parse_mysql_flush(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordFlush));
  context.builder.start_node();
  while !context.is_at_statement_end::<MysqlDialect>() {
    context.eat_next_significant_token::<MysqlDialect>();
  }
  context.builder.finish_node(FlushStatement);
}
