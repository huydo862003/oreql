use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `ALTER TABLE ... SET TAGS ('key' = 'val')`
pub fn parse_databricks_alter_table_set_tags(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // SET
  context.eat_next_significant_token::<DatabricksDialect>(); // TAGS
  DatabricksDialect::parse_atom(context); // ('key' = 'val', ...)
  context.builder.finish_node(AlterSetTagsClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... UNSET TAGS ('key')`
pub fn parse_databricks_alter_table_unset_tags(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordUnset));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // UNSET
  context.eat_next_significant_token::<DatabricksDialect>(); // TAGS
  DatabricksDialect::parse_atom(context); // ('key', ...)
  context.builder.finish_node(AlterUnsetTagsClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... CLUSTER BY (cols)` for liquid clustering
pub fn parse_databricks_alter_table_cluster_by(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordClusterBy));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // CLUSTER BY
  DatabricksDialect::parse_atom(context); // (col, ...)
  context.builder.finish_node(AlterTableClusterByClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET OWNER TO principal`
pub fn parse_databricks_alter_table_set_owner(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // SET
  context.eat_next_significant_token::<DatabricksDialect>(); // OWNER
  context.eat_if::<DatabricksDialect>(KeywordTo);
  DatabricksDialect::parse_identifier(context); // principal
  context.builder.finish_node(AlterOwnerToClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... ADD [IF NOT EXISTS] PARTITION (col=val [, ...])`
pub fn parse_databricks_alter_table_add_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // ADD
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordIf) {
    context.parse_if_not_exists_clause::<DatabricksDialect>();
  }
  while context.is_at_significant_kind::<DatabricksDialect>(KeywordPartition) {
    context.eat_next_significant_token::<DatabricksDialect>(); // PARTITION
    if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
      DatabricksDialect::parse_atom(context);
    }
  }
  context.builder.finish_node(AddPartitionClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... DROP [IF EXISTS] PARTITION (col=val [, ...])`
pub fn parse_databricks_alter_table_drop_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // DROP
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordIf) {
    context.parse_if_exists_clause::<DatabricksDialect>();
  }
  while context.is_at_significant_kind::<DatabricksDialect>(KeywordPartition) {
    context.eat_next_significant_token::<DatabricksDialect>(); // PARTITION
    if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
      DatabricksDialect::parse_atom(context);
    }
  }
  context.builder.finish_node(DropPartitionClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... UNSET TBLPROPERTIES (...)`
pub fn parse_databricks_alter_table_unset_tblproperties(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordUnset));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // UNSET
  context.eat_if::<DatabricksDialect>(KeywordTblproperties);
  DatabricksDialect::parse_atom(context); // ('key', ...)
  context.builder.finish_node(AlterTableUnsetPropertiesClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET LOCATION 'path'`
pub fn parse_databricks_alter_table_set_location(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // SET
  context.eat_next_significant_token::<DatabricksDialect>(); // LOCATION
  DatabricksDialect::parse_expression(context); // 'path'
  context.builder.finish_node(AlterSetLocationClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET TBLPROPERTIES (...)`
pub fn parse_databricks_alter_table_set_tblproperties(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // SET
  context.eat_if::<DatabricksDialect>(KeywordTblproperties); // TBLPROPERTIES
  DatabricksDialect::parse_atom(context); // ('key'='val', ...)
  context.builder.finish_node(AlterSetTblpropertiesClause);
}

/// [Dispatch handler] Parse `SET ROW FILTER func ON (cols)` in ALTER TABLE
pub fn parse_databricks_alter_table_set_row_filter(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // SET
  context.eat_next_significant_token::<DatabricksDialect>(); // ROW
  context.eat_next_significant_token::<DatabricksDialect>(); // FILTER
  DatabricksDialect::parse_name_reference(context); // func_name
  if context.eat_if::<DatabricksDialect>(KeywordOn) {
    DatabricksDialect::parse_atom(context); // (col1, col2)
  }
  context.builder.finish_node(AlterSetRowFilterClause);
}

/// [Dispatch handler] Parse `DROP ROW FILTER` in ALTER TABLE
pub fn parse_databricks_alter_table_drop_row_filter(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // DROP
  context.eat_next_significant_token::<DatabricksDialect>(); // ROW
  context.eat_next_significant_token::<DatabricksDialect>(); // FILTER
  context.builder.finish_node(AlterDropRowFilterClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... RENAME PARTITION (old_spec) TO (new_spec)`
pub fn parse_databricks_alter_table_rename_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordRename));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // RENAME
  context.eat_next_significant_token::<DatabricksDialect>(); // PARTITION
  if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
    DatabricksDialect::parse_atom(context); // (old_spec)
  }
  context.eat_if::<DatabricksDialect>(KeywordTo);
  if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
    DatabricksDialect::parse_atom(context); // (new_spec)
  }
  context.builder.finish_node(RenamePartitionClause);
}

/// [Dispatch handler] Parse `ALTER VIEW v AS SELECT ...`: redefines the view body
pub fn parse_databricks_alter_view_as(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordAs));
  context.eat_next_significant_token::<DatabricksDialect>(); // AS
  DatabricksDialect::parse_dml_query_statement(context);
}

/// [Dispatch handler] Parse `PARTITION (key=val) SET LOCATION 'path'` in ALTER TABLE
pub fn parse_databricks_alter_table_partition_set_location(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordPartition));
  context.eat_next_significant_token::<DatabricksDialect>(); // PARTITION
  if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
    DatabricksDialect::parse_atom(context); // (key=val)
  }
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordSet) {
    context.eat_next_significant_token::<DatabricksDialect>(); // SET
    context.eat_next_significant_token::<DatabricksDialect>(); // LOCATION
    DatabricksDialect::parse_expression(context); // 'path'
  }
}
