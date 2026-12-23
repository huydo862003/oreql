use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::TsqlDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse T-SQL `CREATE INDEX ... WITH (option = val, ...)`
/// (wired via create index dispatch table)
#[inline]
pub fn parse_tsql_index_with(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  context.parse_parenthesized_expression_list::<TsqlDialect>();
  context.builder.finish_node(OreqlSyntaxKind::WithProperty);
}
