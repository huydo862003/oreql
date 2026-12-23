use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::tsql::handlers::commands::backup::parse_tsql_backup_or_restore;

/// [Dispatch handler] Parse T-SQL `RESTORE DATABASE|LOG name [FROM device] [WITH ...]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_restore_statement(context: &mut ParserContext<'_>) {
  parse_tsql_backup_or_restore(
    context,
    OreqlSyntaxKind::RestoreStatement,
    OreqlSyntaxKind::KeywordFrom,
  );
}
