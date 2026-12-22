use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse MySQL `SIGNAL condition [SET ...]`
pub fn parse_mysql_signal(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordSignal));
  context.parse_signal_statement::<MysqlDialect>();
}

/// [Dispatch handler] Parse MySQL `RESIGNAL [condition] [SET ...]`
pub fn parse_mysql_resignal(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordResignal));
  context.parse_resignal_statement::<MysqlDialect>();
}

/// [Dispatch handler] Parse MySQL `DO expr`: evaluate expression without result set
pub fn parse_mysql_do(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordDo));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // DO
  if !context.is_at_statement_end::<MysqlDialect>() {
    MysqlDialect::parse_expression(context);
  }
  context.builder.finish_node(DoStatement);
}

/// [Dispatch handler] Parse MySQL `LOCK TABLES table [READ | WRITE]`
pub fn parse_mysql_lock_tables(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordLock));
  context.builder.start_node();
  while !context.is_at_statement_end::<MysqlDialect>() {
    context.eat_next_significant_token::<MysqlDialect>();
  }
  context.builder.finish_node(LockTablesStatement);
}

/// [Dispatch handler] Parse MySQL `UNLOCK TABLES`
pub fn parse_mysql_unlock_tables(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordUnlock));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // UNLOCK
  context.eat_if::<MysqlDialect>(KeywordTables);
  context.builder.finish_node(UnlockTablesStatement);
}

/// [Dispatch handler] Parse MySQL `CHECKSUM TABLE table`
pub fn parse_mysql_checksum_table(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordChecksum));
  context.builder.start_node();
  while !context.is_at_statement_end::<MysqlDialect>() {
    context.eat_next_significant_token::<MysqlDialect>();
  }
  context.builder.finish_node(ChecksumTableStatement);
}

/// [Dispatch handler] Parse MySQL `RESET MASTER | SLAVE`
pub fn parse_mysql_reset(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordReset));
  context.builder.start_node();
  while !context.is_at_statement_end::<MysqlDialect>() {
    context.eat_next_significant_token::<MysqlDialect>();
  }
  context.builder.finish_node(ResetStatement);
}
