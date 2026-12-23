use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::TsqlDialect;
use crate::dialects::tsql::handlers::ddl::parse_tsql_object_clauses;

/// [Dispatch handler] Parse T-SQL `OPEN { cursor_name | MASTER KEY ... | SYMMETRIC KEY name ... }`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_open_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // OPEN
  parse_tsql_object_clauses(context);
  context.builder.finish_node(OreqlSyntaxKind::OpenStatement);
}
