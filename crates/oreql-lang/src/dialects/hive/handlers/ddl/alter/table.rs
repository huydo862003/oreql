use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `ALTER TABLE ... ADD COLUMNS (col_name type [, ...])` (Hive paren-enclosed column list)
pub fn parse_alter_table_add_columns(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ADD
  // Accept both COLUMN (singular) and COLUMNS (plural) forms
  if context.is_at_significant_kind::<HiveDialect>(KeywordColumn)
    || context.is_at_significant_kind::<HiveDialect>(KeywordColumns)
  {
    context.eat_next_significant_token::<HiveDialect>();
  }
  if context.eat_if::<HiveDialect>(LParen) {
    while !matches!(
      context.next_significant_kind::<HiveDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      context.parse_non_cta_column_definition::<HiveDialect>();
      if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<HiveDialect>(RParen);
  } else {
    // `ADD COLUMN col_name type` without parentheses
    context.parse_non_cta_column_definition::<HiveDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableAddColumnClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... ADD [IF NOT EXISTS] PARTITION (col=val) [LOCATION '...'] ...`
pub fn parse_alter_table_add_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ADD
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordIf) {
    context.parse_if_not_exists_clause::<HiveDialect>();
  }
  while context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::super::parse_partition_spec(context);
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordLocation) {
      context.eat_next_significant_token::<HiveDialect>(); // LOCATION
      HiveDialect::parse_expression(context);
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AddPartitionClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... DROP [IF EXISTS] PARTITION (col=val) [RESTRICT|CASCADE]`
pub fn parse_alter_table_drop_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // DROP
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordIf) {
    context.parse_if_exists_clause::<HiveDialect>();
  }
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::super::parse_partition_spec(context);
  }
  if matches!(
    context.next_significant_kind::<HiveDialect>(),
    OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
  ) {
    context.parse_drop_behavior_clause::<HiveDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DropPartitionClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... CHANGE [COLUMN] old_col new_col type`
pub fn parse_alter_table_change_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordChange));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // CHANGE
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordColumn);
  HiveDialect::parse_identifier(context); // old col name
  HiveDialect::parse_identifier(context); // new col name
  HiveDialect::parse_data_type(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableChangeColumnClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET LOCATION '/path'`
pub fn parse_alter_table_set_location(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordLocation);
  HiveDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterSetLocationClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET FILEFORMAT format`
pub fn parse_alter_table_set_fileformat(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordFileformat);
  HiveDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterSetFileformatClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET SERDE 'class' [WITH SERDEPROPERTIES (...)]`
pub fn parse_alter_table_set_serde(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordSerde);
  HiveDialect::parse_expression(context); // serde class name
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordWith) {
    context.eat_next_significant_token::<HiveDialect>(); // WITH
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordSerdeproperties);
    HiveDialect::parse_atom(context); // (key=val, ...)
  }
  context.builder.finish_node(OreqlSyntaxKind::SetSerdeClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... TOUCH [PARTITION (...)]`
pub fn parse_alter_table_touch(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordTouch));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // TOUCH
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::super::parse_partition_spec(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTouchClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... ARCHIVE PARTITION (...)` or `... UNARCHIVE PARTITION (...)`
pub fn parse_alter_table_archive(context: &mut ParserContext<'_>) {
  let is_archive = context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordArchive);
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ARCHIVE or UNARCHIVE
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::super::parse_partition_spec(context);
  }
  if is_archive {
    context
      .builder
      .finish_node(OreqlSyntaxKind::AlterArchiveClause);
  } else {
    context
      .builder
      .finish_node(OreqlSyntaxKind::AlterUnarchiveClause);
  }
}

/// [Dispatch handler] Parse `ALTER TABLE ... ENABLE NO_DROP [CASCADE]` / `... DISABLE NO_DROP`
/// or `ALTER TABLE ... ENABLE OFFLINE` / `... DISABLE OFFLINE`
pub fn parse_alter_table_enable_disable(context: &mut ParserContext<'_>) {
  let is_enable = context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordEnable);
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ENABLE or DISABLE
  // NO_DROP or OFFLINE appear as identifiers since they are not keywords
  if !matches!(
    context.next_significant_kind::<HiveDialect>(),
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon
  ) {
    context.eat_next_significant_token::<HiveDialect>(); // NO_DROP or OFFLINE
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordCascade);
  if is_enable {
    context
      .builder
      .finish_node(OreqlSyntaxKind::AlterEnableClause);
  } else {
    context
      .builder
      .finish_node(OreqlSyntaxKind::AlterDisableClause);
  }
}

/// [Dispatch handler] Parse `ALTER TABLE ... COMPACT 'compaction_type'`
pub fn parse_alter_table_compact(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordCompact));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // COMPACT
  HiveDialect::parse_expression(context); // 'major' or 'minor'
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterCompactClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... NOT SKEWED` or `ALTER TABLE ... NOT STORED AS DIRECTORIES`
pub fn parse_alter_table_not_skewed(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordNot));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // NOT
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSkewed) {
    context.eat_next_significant_token::<HiveDialect>(); // SKEWED
  } else if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordStored) {
    context.eat_next_significant_token::<HiveDialect>(); // STORED
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordAs);
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordDirectories);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterNotSkewedClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... EXCHANGE PARTITION (...) WITH TABLE other_table`
pub fn parse_alter_table_exchange_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordExchange));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // EXCHANGE
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::super::parse_partition_spec(context);
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordWith);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
  HiveDialect::parse_name_reference(context); // other table
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterExchangePartitionClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... REPLACE COLUMNS (col_def [, col_def ...])`
pub fn parse_alter_table_replace_columns(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordReplace));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // REPLACE
  // Accept both COLUMN (singular) and COLUMNS (plural) forms
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordColumn)
    || context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordColumns)
  {
    context.eat_next_significant_token::<HiveDialect>();
  }
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::LParen) {
    while !matches!(
      context.next_significant_kind::<HiveDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      context.parse_non_cta_column_definition::<HiveDialect>();
      if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterReplaceColumnsClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET TBLPROPERTIES (...)`
pub fn parse_alter_table_set_tblproperties(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTblproperties);
  HiveDialect::parse_atom(context); // ('key'='val', ...)
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterSetTblpropertiesClause);
}

/// [Dispatch handler] Parse `ALTER TABLE ... SET SERDEPROPERTIES (...)`
pub fn parse_alter_table_set_serdeproperties(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordSerdeproperties);
  HiveDialect::parse_atom(context); // ('key'='val', ...)
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterSetSerdepropertiesClause);
}
