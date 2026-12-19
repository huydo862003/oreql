use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;

/// Parse T-SQL `BULK INSERT table FROM 'data_file' [WITH (...)]`
#[inline]
pub fn parse_tsql_bulk_insert_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // BULK
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordInsert,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "INSERT" },
  );
  TsqlDialect::parse_table_reference(context);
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

/// Parse T-SQL `UPDATE STATISTICS table [index | (index, ...)] [WITH ...]`
#[inline]
pub fn parse_tsql_update_statistics_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // UPDATE
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordStatistics,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "STATISTICS",
    },
  );
  TsqlDialect::parse_table_reference(context);
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_identifier_list::<TsqlDialect>();
  } else if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
    TsqlDialect::parse_identifier(context);
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::UpdateStatisticsStatement);
}
