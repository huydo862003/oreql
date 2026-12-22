use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::dml::parse_tsql_expression_list;

/// [Dispatch handler] Parse T-SQL `RECEIVE [TOP (n)] cols FROM queue [INTO table] [WHERE ...]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_receive_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // RECEIVE
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordTop) {
    context.parse_select_top_modifier::<TsqlDialect>();
  }
  if !context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordFrom) {
    parse_tsql_expression_list(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordFrom,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "FROM" },
  );
  TsqlDialect::parse_name_reference(context);
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordInto) {
    context.builder.start_node();
    context.eat_next_significant_token::<TsqlDialect>(); // INTO
    TsqlDialect::parse_name_reference(context);
    context.builder.finish_node(OreqlSyntaxKind::IntoClause);
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWhere) {
    TsqlDialect::parse_where_clause(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReceiveStatement);
}
