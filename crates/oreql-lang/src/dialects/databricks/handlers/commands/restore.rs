use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `RESTORE TABLE t TO VERSION AS OF version_id`
/// or `RESTORE TABLE t TO TIMESTAMP AS OF timestamp`
#[inline]
pub fn parse_databricks_restore_table(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordRestore));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // RESTORE
  context.eat_if::<DatabricksDialect>(KeywordTable);
  DatabricksDialect::parse_identifier(context); // table name
  // TO VERSION AS OF expr | TO TIMESTAMP AS OF expr
  while !context.is_at_statement_end::<DatabricksDialect>() {
    context.eat_next_significant_token::<DatabricksDialect>();
  }
  context.builder.finish_node(RestoreStatement);
}
