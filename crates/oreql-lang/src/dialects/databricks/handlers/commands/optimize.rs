use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `OPTIMIZE TABLE t [WHERE cond] [ZORDER BY (col...)]`
#[inline]
pub fn parse_databricks_optimize_table(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordOptimize));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // OPTIMIZE
  context.eat_if::<DatabricksDialect>(KeywordTable);
  DatabricksDialect::parse_identifier(context);
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordWhere) {
    DatabricksDialect::parse_where_clause(context);
  }
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordZorder) {
    context.builder.start_node();
    context.eat_next_significant_token::<DatabricksDialect>(); // ZORDER
    context.eat_next_significant_token::<DatabricksDialect>(); // BY
    DatabricksDialect::parse_expression(context);
    while context.eat_if::<DatabricksDialect>(Comma) {
      DatabricksDialect::parse_expression(context);
    }
    context.builder.finish_node(ClusterByClause);
  }
  context.builder.finish_node(OptimizeTableStatement);
}
