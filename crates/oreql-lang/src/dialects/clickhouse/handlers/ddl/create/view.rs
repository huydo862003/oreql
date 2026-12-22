use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::ClickhouseDialect;

/// [Dispatch handler] Parse `TO target` clause for ClickHouse MATERIALIZED VIEW
#[inline]
pub fn parse_clickhouse_materialized_view_to_clause(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<ClickhouseDialect>(); // TO
  ClickhouseDialect::parse_name_reference(context);
}

/// [Dispatch handler] Parse `REFRESH EVERY n UNIT` for ClickHouse refreshable materialized views
#[inline]
pub fn parse_clickhouse_refresh_every(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordRefresh));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // REFRESH
  context.eat_next_significant_token::<ClickhouseDialect>(); // EVERY
  // eat the interval amount and unit (n HOUR, etc.)
  while !context.is_at_statement_end::<ClickhouseDialect>()
    && !context.is_at_significant_kind::<ClickhouseDialect>(KeywordAs)
  {
    context.eat_next_significant_token::<ClickhouseDialect>();
  }
  context.builder.finish_node(RefreshEveryClause);
}
