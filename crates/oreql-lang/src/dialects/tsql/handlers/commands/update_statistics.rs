use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;

/// [Dispatch handler] Parse T-SQL `UPDATE STATISTICS table [index | (index, ...)] [WITH ...]`
/// (wired via statement dispatch table)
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
  TsqlDialect::parse_name_reference(context);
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
