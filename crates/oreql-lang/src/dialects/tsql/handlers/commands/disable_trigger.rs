use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::tsql::handlers::commands::enable_trigger::parse_tsql_enable_or_disable;

/// [Dispatch handler] Parse T-SQL `DISABLE TRIGGER ... ON ...`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_disable_statement(context: &mut ParserContext<'_>) {
  parse_tsql_enable_or_disable(
    context,
    OreqlSyntaxKind::DisableStatement,
  );
}
