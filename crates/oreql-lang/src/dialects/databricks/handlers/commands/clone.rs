use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `CLONE target [SHALLOW] CLONE source` (Databricks table clone)
pub fn parse_databricks_clone(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordClone));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // CLONE (target table keyword)
  DatabricksDialect::parse_name_reference(context); // target table
  context.eat_if::<DatabricksDialect>(KeywordShallow);
  context.eat_if::<DatabricksDialect>(KeywordClone); // CLONE
  DatabricksDialect::parse_name_reference(context); // source table
  context.builder.finish_node(CloneStatement);
}
