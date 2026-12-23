use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;

/// [Dispatch handler] Parse T-SQL `BULK INSERT table FROM 'data_file' [WITH (...)]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_bulk_insert_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // BULK
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordInsert,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "INSERT" },
  );
  TsqlDialect::parse_name_reference(context);
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordFrom,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "FROM" },
  );
  TsqlDialect::parse_expression(context);
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::BulkInsertStatement);
}
