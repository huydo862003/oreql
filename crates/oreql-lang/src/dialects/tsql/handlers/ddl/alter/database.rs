use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;
use crate::dialects::tsql::handlers::ddl::parse_tsql_object_clauses;

/// [Dispatch handler] Parse T-SQL `ALTER DATABASE name SET ...` (note: `parse_alter` already called `start_node` and ate `ALTER`)
#[inline]
pub fn parse_tsql_alter_database_tail(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // DATABASE
  TsqlDialect::parse_identifier(context);
  parse_tsql_object_clauses(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterDatabaseStatement);
}
