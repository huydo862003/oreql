use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `EXPLAIN PLAN FOR <statement>` (wired via statement dispatch)
#[inline]
pub fn parse_oracle_explain(context: &mut ParserContext<'_>) {
  let second_idx = context.get_token_index_of_nth_significant::<OracleDialect>(1);
  if context.peek_nth_token::<OracleDialect>(second_idx).kind != OreqlSyntaxKind::KeywordPlan {
    context.parse_explain::<OracleDialect>();
    return;
  }
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // EXPLAIN
  context.eat_next_significant_token::<OracleDialect>(); // PLAN
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordFor);
  OracleDialect::parse_statement(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExplainStatement);
}
