use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `INSERT OVERWRITE DIRECTORY 'path' USING format SELECT ...` (Databricks/Hive)
pub fn parse_databricks_insert_overwrite_directory(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordInsert));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // INSERT
  context.eat_if::<DatabricksDialect>(KeywordOverwrite); // OVERWRITE
  context.eat_if::<DatabricksDialect>(KeywordDirectory); // DIRECTORY
  DatabricksDialect::parse_expression(context); // 'path'
  // Optional USING format
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordUsing) {
    context.eat_next_significant_token::<DatabricksDialect>(); // USING
    context.eat_next_significant_token::<DatabricksDialect>(); // format name (PARQUET, CSV, etc.)
  }
  // SELECT query body
  DatabricksDialect::parse_dml_query_statement(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::InsertDirectoryStatement);
}

/// [Dispatch handler] Parse `INSERT * [EXCEPT (cols)]` in MERGE WHEN THEN context (Databricks star insert)
pub fn parse_databricks_merge_insert_star(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordInsert)
  );
  context.eat_next_significant_token::<DatabricksDialect>(); // INSERT
  context.eat_next_significant_token::<DatabricksDialect>(); // *
  // Optional EXCEPT (cols)
  if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordExcept) {
    context.eat_next_significant_token::<DatabricksDialect>(); // EXCEPT
    if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::LParen) {
      DatabricksDialect::parse_atom(context);
    }
  }
}

/// [Dispatch handler] Parse `REPLACE WHERE condition` in INSERT pre-body position (Databricks Delta)
pub fn parse_insert_replace_where(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordReplace)
  );
  context.eat_next_significant_token::<DatabricksDialect>(); // REPLACE
  context.eat_next_significant_token::<DatabricksDialect>(); // WHERE
  DatabricksDialect::parse_expression(context);
}

/// [Dispatch handler] Parse `REPLACE USING` in INSERT pre-body position (Databricks Delta)
pub fn parse_insert_replace_using(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordReplace)
  );
  context.eat_next_significant_token::<DatabricksDialect>(); // REPLACE
  context.eat_next_significant_token::<DatabricksDialect>(); // USING
}

/// [Dispatch handler] Parse `REPLACE ON (cols)` in INSERT pre-body position (Databricks Delta)
pub fn parse_insert_replace_on(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordReplace)
  );
  context.eat_next_significant_token::<DatabricksDialect>(); // REPLACE
  context.eat_next_significant_token::<DatabricksDialect>(); // ON
  if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::LParen) {
    DatabricksDialect::parse_atom(context);
  }
}

/// [Dispatch handler] Parse `PARTITION (col=val [, col=val...])` in INSERT pre-body position
pub fn parse_insert_partition_spec(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordPartition)
  );
  context.eat_next_significant_token::<DatabricksDialect>(); // PARTITION
  if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::LParen) {
    DatabricksDialect::parse_atom(context);
  }
}
