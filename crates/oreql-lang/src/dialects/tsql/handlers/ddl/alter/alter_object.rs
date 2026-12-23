use super::super::parse_tsql_object_clauses;
use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;

/// [Dispatch handler] Parse T-SQL generic `ALTER <object> ...` tail (note: `parse_alter` already called `start_node` and ate `ALTER`)
#[inline]
pub fn parse_tsql_alter_object_tail(context: &mut ParserContext<'_>) {
  parse_tsql_object_clauses(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterObjectStatement);
}
