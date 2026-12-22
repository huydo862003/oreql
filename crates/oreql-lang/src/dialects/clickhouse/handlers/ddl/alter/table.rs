use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::ClickhouseDialect;

/// [Dispatch handler] Parse ClickHouse `CLEAR COLUMN [IF EXISTS] col [IN PARTITION expr]`
pub fn parse_clickhouse_alter_table_clear_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordClear));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // CLEAR
  context.eat_next_significant_token::<ClickhouseDialect>(); // COLUMN
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context); // col
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context); // partition expr
  }
  context.builder.finish_node(AlterTableClearColumnClause);
}

/// [Dispatch handler] Parse ClickHouse `COMMENT COLUMN [IF EXISTS] col 'text'`
pub fn parse_clickhouse_alter_table_comment_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordComment));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // COMMENT
  context.eat_next_significant_token::<ClickhouseDialect>(); // COLUMN
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context); // col
  context.eat_next_significant_token::<ClickhouseDialect>(); // 'text'
  context.builder.finish_node(AlterTableCommentColumnClause);
}

/// [Dispatch handler] Parse ClickHouse `MODIFY COLUMN [IF EXISTS] col [type ...]`
pub fn parse_clickhouse_alter_table_modify_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MODIFY
  context.eat_next_significant_token::<ClickhouseDialect>(); // COLUMN
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_cta_column_definition(context);
  context.builder.finish_node(AlterTableModifyColumnClause);
}

/// [Dispatch handler] Parse ClickHouse `MATERIALIZE COLUMN col [IN PARTITION expr]`
pub fn parse_clickhouse_alter_table_materialize_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordMaterialize));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MATERIALIZE
  context.eat_next_significant_token::<ClickhouseDialect>(); // COLUMN
  ClickhouseDialect::parse_name_reference(context); // col
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(AlterTableMaterializeColumnClause);
}

/// [Dispatch handler] Parse ClickHouse `DETACH PARTITION|PART expr`
pub fn parse_clickhouse_alter_table_detach_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordDetach));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // DETACH
  context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION|PART
  ClickhouseDialect::parse_expression(context);
  context.builder.finish_node(AlterTableDetachPartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `DROP PARTITION|PART expr` or `DROP DETACHED PARTITION|PART [ALL|expr]`
pub fn parse_clickhouse_alter_table_drop_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // DROP
  // eat optional DETACHED keyword
  context.eat_if::<ClickhouseDialect>(KeywordDetached);
  context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION|PART
  // eat optional ALL or the partition expression
  if !context.eat_if::<ClickhouseDialect>(KeywordAll) {
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(AlterTableDropPartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `ATTACH PARTITION|PART expr [FROM t]`
pub fn parse_clickhouse_alter_table_attach_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordAttach));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // ATTACH
  context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION|PART
  ClickhouseDialect::parse_expression(context);
  if context.eat_if::<ClickhouseDialect>(KeywordFrom) {
    ClickhouseDialect::parse_name_reference(context); // source table
  }
  context.builder.finish_node(AlterTableAttachPartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `REPLACE PARTITION expr FROM t`
pub fn parse_clickhouse_alter_table_replace_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordReplace));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // REPLACE
  context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
  ClickhouseDialect::parse_expression(context);
  context.eat_next_significant_token::<ClickhouseDialect>(); // FROM
  ClickhouseDialect::parse_name_reference(context); // source table
  context
    .builder
    .finish_node(AlterTableReplacePartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `MOVE PARTITION|PART expr TO TABLE t | DISK 'name' | VOLUME 'name'`
pub fn parse_clickhouse_alter_table_move_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordMove));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MOVE
  context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION|PART
  ClickhouseDialect::parse_expression(context);
  context.eat_next_significant_token::<ClickhouseDialect>(); // TO
  context.eat_next_significant_token::<ClickhouseDialect>(); // TABLE|DISK|VOLUME
  ClickhouseDialect::parse_expression(context); // target
  context.builder.finish_node(AlterTableMovePartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `FREEZE [PARTITION expr] [WITH NAME 'name']`
pub fn parse_clickhouse_alter_table_freeze_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordFreeze));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // FREEZE
  if context.eat_if::<ClickhouseDialect>(KeywordPartition) {
    ClickhouseDialect::parse_expression(context);
  }
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordWith) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // WITH
    context.eat_next_significant_token::<ClickhouseDialect>(); // NAME
    context.eat_next_significant_token::<ClickhouseDialect>(); // 'name'
  }
  context.builder.finish_node(AlterTableFreezePartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `UNFREEZE [PARTITION expr] WITH NAME 'name'`
pub fn parse_clickhouse_alter_table_unfreeze_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordUnfreeze));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // UNFREEZE
  if context.eat_if::<ClickhouseDialect>(KeywordPartition) {
    ClickhouseDialect::parse_expression(context);
  }
  context.eat_next_significant_token::<ClickhouseDialect>(); // WITH
  context.eat_next_significant_token::<ClickhouseDialect>(); // NAME
  context.eat_next_significant_token::<ClickhouseDialect>(); // 'name'
  context
    .builder
    .finish_node(AlterTableUnfreezePartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `FETCH PARTITION|PART expr FROM 'zk-path'`
pub fn parse_clickhouse_alter_table_fetch_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordFetch));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // FETCH
  context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION|PART
  ClickhouseDialect::parse_expression(context);
  context.eat_next_significant_token::<ClickhouseDialect>(); // FROM
  context.eat_next_significant_token::<ClickhouseDialect>(); // 'zk-path'
  context.builder.finish_node(AlterTableFetchPartitionClause);
}

/// [Dispatch handler] Parse ClickHouse `ADD INDEX idx expr TYPE type GRANULARITY n`
pub fn parse_clickhouse_alter_table_add_index(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // ADD
  context.eat_next_significant_token::<ClickhouseDialect>(); // INDEX
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_not_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context); // idx name
  ClickhouseDialect::parse_expression(context); // index expression
  if context.eat_if::<ClickhouseDialect>(KeywordType) {
    ClickhouseDialect::parse_name_reference(context); // type name
  }
  if context.eat_if::<ClickhouseDialect>(KeywordGranularity) {
    ClickhouseDialect::parse_expression(context); // granularity value
  }
  context.builder.finish_node(AlterTableAddIndexClause);
}

/// [Dispatch handler] Parse ClickHouse `DROP INDEX idx`
pub fn parse_clickhouse_alter_table_drop_index(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // DROP
  context.eat_next_significant_token::<ClickhouseDialect>(); // INDEX
  ClickhouseDialect::parse_name_reference(context); // idx
  context.builder.finish_node(AlterTableDropIndexClause);
}

/// [Dispatch handler] Parse ClickHouse `MATERIALIZE INDEX idx [IN PARTITION expr]`
pub fn parse_clickhouse_alter_table_materialize_index(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordMaterialize));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MATERIALIZE
  context.eat_next_significant_token::<ClickhouseDialect>(); // INDEX
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context); // idx
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(AlterTableMaterializeIndexClause);
}

/// [Dispatch handler] Parse ClickHouse `CLEAR INDEX idx IN PARTITION expr`
pub fn parse_clickhouse_alter_table_clear_index(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordClear));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // CLEAR
  context.eat_next_significant_token::<ClickhouseDialect>(); // INDEX
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context); // idx
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(AlterTableClearIndexClause);
}

/// [Dispatch handler] Parse ClickHouse `MODIFY QUERY SELECT ...` (redefine MV query)
pub fn parse_clickhouse_alter_table_modify_query(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MODIFY
  context.eat_next_significant_token::<ClickhouseDialect>(); // QUERY
  ClickhouseDialect::parse_statement(context);
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse ClickHouse `MODIFY ORDER BY expr`
pub fn parse_clickhouse_alter_table_modify_order_by(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MODIFY
  context.eat_next_significant_token::<ClickhouseDialect>(); // ORDER BY
  ClickhouseDialect::parse_expression(context);
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse ClickHouse `MODIFY SAMPLE BY expr`
pub fn parse_clickhouse_alter_table_modify_sample_by(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MODIFY
  context.eat_next_significant_token::<ClickhouseDialect>(); // SAMPLE
  context.eat_next_significant_token::<ClickhouseDialect>(); // BY
  ClickhouseDialect::parse_expression(context);
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse ClickHouse `MODIFY TTL expr [TO DISK|VOLUME 'name'] [DELETE]`
pub fn parse_clickhouse_alter_table_modify_ttl(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MODIFY
  context.eat_next_significant_token::<ClickhouseDialect>(); // TTL
  ClickhouseDialect::parse_expression(context);
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse ClickHouse `REMOVE TTL`
pub fn parse_clickhouse_alter_table_remove_ttl(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordRemove));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // REMOVE
  context.eat_next_significant_token::<ClickhouseDialect>(); // TTL
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse ClickHouse `MODIFY SETTING key = val [, ...]`
pub fn parse_clickhouse_alter_table_modify_setting(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MODIFY
  context.eat_next_significant_token::<ClickhouseDialect>(); // SETTING
  ClickhouseDialect::parse_expression(context);
  while context.eat_if::<ClickhouseDialect>(Comma) {
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse ClickHouse `RESET SETTING key [, key ...]`
pub fn parse_clickhouse_alter_table_reset_setting(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordReset));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // RESET
  context.eat_next_significant_token::<ClickhouseDialect>(); // SETTING
  ClickhouseDialect::parse_name_reference(context);
  while context.eat_if::<ClickhouseDialect>(Comma) {
    ClickhouseDialect::parse_name_reference(context);
  }
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse ClickHouse `ADD PROJECTION [IF NOT EXISTS] name (SELECT ...)`
pub fn parse_clickhouse_alter_table_add_projection(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // ADD
  context.eat_next_significant_token::<ClickhouseDialect>(); // PROJECTION
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_not_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context); // projection name
  // (SELECT ...) definition: parse as subquery expression (LParen handled inside parse_expression)
  if context.is_at_significant_kind::<ClickhouseDialect>(LParen) {
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(AlterTableAddProjectionClause);
}

/// [Dispatch handler] Parse ClickHouse `DROP PROJECTION [IF EXISTS] name`
pub fn parse_clickhouse_alter_table_drop_projection(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // DROP
  context.eat_next_significant_token::<ClickhouseDialect>(); // PROJECTION
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context);
  context.builder.finish_node(AlterTableDropProjectionClause);
}

/// [Dispatch handler] Parse ClickHouse `MATERIALIZE PROJECTION name [IN PARTITION expr]`
pub fn parse_clickhouse_alter_table_materialize_projection(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordMaterialize));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MATERIALIZE
  context.eat_next_significant_token::<ClickhouseDialect>(); // PROJECTION
  ClickhouseDialect::parse_name_reference(context);
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(AlterTableMaterializeProjectionClause);
}

/// [Dispatch handler] Parse ClickHouse `CLEAR PROJECTION name [IN PARTITION expr]`
pub fn parse_clickhouse_alter_table_clear_projection(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordClear));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // CLEAR
  context.eat_next_significant_token::<ClickhouseDialect>(); // PROJECTION
  ClickhouseDialect::parse_name_reference(context);
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(AlterTableClearProjectionClause);
}

/// [Dispatch handler] Parse ClickHouse `ADD STATISTICS [IF NOT EXISTS] col TYPE stat_type`
pub fn parse_clickhouse_alter_table_add_statistics(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // ADD
  context.eat_next_significant_token::<ClickhouseDialect>(); // STATISTICS
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_not_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context); // col
  context.eat_next_significant_token::<ClickhouseDialect>(); // TYPE
  ClickhouseDialect::parse_expression(context); // stat_type
  context.builder.finish_node(AlterTableAddStatisticsClause);
}

/// [Dispatch handler] Parse ClickHouse `MODIFY STATISTICS col TYPE stat_type`
pub fn parse_clickhouse_alter_table_modify_statistics(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MODIFY
  context.eat_next_significant_token::<ClickhouseDialect>(); // STATISTICS
  ClickhouseDialect::parse_name_reference(context); // col
  context.eat_next_significant_token::<ClickhouseDialect>(); // TYPE
  ClickhouseDialect::parse_expression(context); // stat_type
  context
    .builder
    .finish_node(AlterTableModifyStatisticsClause);
}

/// [Dispatch handler] Parse ClickHouse `DROP STATISTICS [IF EXISTS] col`
pub fn parse_clickhouse_alter_table_drop_statistics(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // DROP
  context.eat_next_significant_token::<ClickhouseDialect>(); // STATISTICS
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context);
  context.builder.finish_node(AlterTableDropStatisticsClause);
}

/// [Dispatch handler] Parse ClickHouse `CLEAR STATISTICS [IF EXISTS] col [IN PARTITION expr]`
pub fn parse_clickhouse_alter_table_clear_statistics(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordClear));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // CLEAR
  context.eat_next_significant_token::<ClickhouseDialect>(); // STATISTICS
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.parse_if_exists_clause::<ClickhouseDialect>();
  }
  ClickhouseDialect::parse_name_reference(context);
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(AlterTableClearStatisticsClause);
}

/// [Dispatch handler] Parse ClickHouse `MATERIALIZE STATISTICS col [IN PARTITION expr]`
pub fn parse_clickhouse_alter_table_materialize_statistics(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordMaterialize));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MATERIALIZE
  context.eat_next_significant_token::<ClickhouseDialect>(); // STATISTICS
  ClickhouseDialect::parse_name_reference(context);
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IN
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(AlterTableMaterializeStatisticsClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... UPDATE col = val [, col = val] WHERE cond`
/// ClickHouse lightweight mutation: rewriting rows in place
pub fn parse_clickhouse_alter_table_update(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordUpdate));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // UPDATE
  // Parse assignments: col = val [, col = val ...]
  context.builder.start_node();
  loop {
    ClickhouseDialect::parse_expression(context); // col = val
    if !context.eat_if::<ClickhouseDialect>(Comma) {
      break;
    }
  }
  context.builder.finish_node(SetClause);
  // WHERE condition
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordWhere) {
    ClickhouseDialect::parse_where_clause(context);
  }
  context.builder.finish_node(AlterTableMutationClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... DELETE WHERE cond`
/// ClickHouse lightweight delete mutation
pub fn parse_clickhouse_alter_table_delete(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordDelete));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // DELETE
  // WHERE condition (required)
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordWhere) {
    ClickhouseDialect::parse_where_clause(context);
  }
  context.builder.finish_node(AlterTableMutationClause);
}
