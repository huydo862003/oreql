use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;
use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;

/// [Dispatch handler] Parse T-SQL `KILL { session_id | QUERY NOTIFICATION SUBSCRIPTION { ALL | id } | STATS JOB id } [WITH STATUSONLY]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_kill_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // KILL
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordQuery) {
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
      TsqlDialect::parse_identifier(context); // NOTIFICATION
    }
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
      TsqlDialect::parse_identifier(context); // SUBSCRIPTION
    }
    if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
      TsqlDialect::parse_expression(context);
    }
  } else if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
    TsqlDialect::parse_identifier(context); // STATS
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
      TsqlDialect::parse_identifier(context); // JOB
    }
    TsqlDialect::parse_expression(context);
  } else {
    TsqlDialect::parse_expression(context);
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::KillStatement);
}
