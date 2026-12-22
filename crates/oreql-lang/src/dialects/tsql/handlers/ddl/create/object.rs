use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_object_clauses;

/// [Dispatch handler] Parse T-SQL generic `CREATE <object> ...`
/// (wired via statement dispatch table for unrecognized CREATE targets)
#[inline]
pub fn parse_tsql_create_object(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // CREATE
  parse_tsql_object_clauses(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateObjectStatement);
}
