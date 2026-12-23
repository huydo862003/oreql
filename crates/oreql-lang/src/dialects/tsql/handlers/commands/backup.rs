use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;
use crate::dialects::tsql::handlers::ddl::{parse_tsql_option_item, parse_tsql_with_clause};

/// Shared helper for T-SQL `BACKUP` and `RESTORE` statements
#[inline]
pub(super) fn parse_tsql_backup_or_restore(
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

/// [Dispatch handler] Parse T-SQL `BACKUP DATABASE|LOG name TO device [WITH ...]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_backup_statement(context: &mut ParserContext<'_>) {
  parse_tsql_backup_or_restore(
    context,
    OreqlSyntaxKind::BackupStatement,
    OreqlSyntaxKind::KeywordTo,
  );
}
