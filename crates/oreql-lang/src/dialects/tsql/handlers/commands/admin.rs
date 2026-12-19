use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::{parse_tsql_option_item, parse_tsql_with_clause};

/// Parse T-SQL `DBCC command [(args)] [WITH option [, ...]]`
#[inline]
pub fn parse_tsql_dbcc_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // DBCC
  TsqlDialect::parse_identifier(context);
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::DbccStatement);
}

/// Parse T-SQL `RECONFIGURE [WITH OVERRIDE]`
#[inline]
pub fn parse_tsql_reconfigure_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // RECONFIGURE
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReconfigureStatement);
}

/// Shared helper for T-SQL `BACKUP` and `RESTORE` statements
#[inline]
fn parse_tsql_backup_or_restore(
  context: &mut ParserContext<'_>,
  node_kind: OreqlSyntaxKind,
  direction_keyword: OreqlSyntaxKind,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // BACKUP | RESTORE
  context.eat_next_significant_token::<TsqlDialect>(); // DATABASE | LOG | ...
  TsqlDialect::parse_identifier(context);
  if context.eat_if::<TsqlDialect>(direction_keyword) {
    loop {
      parse_tsql_option_item(context);
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context.builder.finish_node(node_kind);
}

/// Parse T-SQL `BACKUP DATABASE|LOG name TO device [WITH ...]`
#[inline]
pub fn parse_tsql_backup_statement(context: &mut ParserContext<'_>) {
  parse_tsql_backup_or_restore(
    context,
    OreqlSyntaxKind::BackupStatement,
    OreqlSyntaxKind::KeywordTo,
  );
}

/// Parse T-SQL `RESTORE DATABASE|LOG name [FROM device] [WITH ...]`
#[inline]
pub fn parse_tsql_restore_statement(context: &mut ParserContext<'_>) {
  parse_tsql_backup_or_restore(
    context,
    OreqlSyntaxKind::RestoreStatement,
    OreqlSyntaxKind::KeywordFrom,
  );
}

/// Parse T-SQL `CHECKPOINT [checkpoint_duration]`
#[inline]
pub fn parse_tsql_checkpoint_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // CHECKPOINT
  if !context.is_at_statement_end::<TsqlDialect>() {
    TsqlDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CheckpointStatement);
}

/// Parse T-SQL `KILL { session_id | QUERY NOTIFICATION SUBSCRIPTION { ALL | id } | STATS JOB id } [WITH STATUSONLY]`
#[inline]
pub fn parse_tsql_kill_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // KILL
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordQuery) {
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
      TsqlDialect::parse_identifier(context); // NOTIFICATION
    }
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
      TsqlDialect::parse_identifier(context); // SUBSCRIPTION
    }
    if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
      TsqlDialect::parse_expression(context);
    }
  } else if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
    TsqlDialect::parse_identifier(context); // STATS
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
      TsqlDialect::parse_identifier(context); // JOB
    }
    TsqlDialect::parse_expression(context);
  } else {
    TsqlDialect::parse_expression(context);
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::KillStatement);
}

/// Parse T-SQL `PRINT expr`
#[inline]
pub fn parse_tsql_print_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // PRINT
  TsqlDialect::parse_expression(context);
  context.builder.finish_node(OreqlSyntaxKind::PrintStatement);
}

/// Parse T-SQL `WAITFOR { DELAY | TIME } expr` or `WAITFOR (stmt) [, TIMEOUT expr]`
#[inline]
pub fn parse_tsql_waitfor_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // WAITFOR
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    TsqlDialect::parse_statement(context);
    context.expect::<TsqlDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma)
      && context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier)
    {
      TsqlDialect::parse_identifier(context); // TIMEOUT
      TsqlDialect::parse_expression(context);
    }
  } else {
    TsqlDialect::parse_identifier(context); // DELAY | TIME
    TsqlDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::WaitforStatement);
}

/// Parse T-SQL `SAVE TRAN[SACTION] savepoint_name`
#[inline]
pub fn parse_tsql_save_transaction_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // SAVE
  if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordTransaction) {
    TsqlDialect::parse_identifier(context); // TRAN
  }
  TsqlDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::SavepointStatement);
}
