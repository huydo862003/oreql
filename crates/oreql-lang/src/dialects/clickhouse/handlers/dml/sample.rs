use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::ClickhouseDialect;

/// [Dispatch handler] Parse `SAMPLE n [OFFSET m]` table sampling modifier
///
/// ClickHouse SAMPLE syntax supports:
///   `FROM t SAMPLE 0.1`          : sample 10% of rows
///   `FROM t SAMPLE 1/10`         : sample 1/10 of rows (fraction)
///   `FROM t SAMPLE 0.1 OFFSET 0.5`: sample with offset
#[inline]
pub fn parse_clickhouse_sample_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordSample));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // SAMPLE
  ClickhouseDialect::parse_expression(context); // n (or fraction like 1/10)
  // Optional OFFSET m
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordOffset) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // OFFSET
    ClickhouseDialect::parse_expression(context); // m
  }
  context.builder.finish_node(TableSampleClause);
  context.builder.finish_node(TableSampleExpression);
}
