use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// Parse `ALTER TABLE ... ADD COLUMNS (col_name type [, ...])` (Hive paren-enclosed column list)
pub fn parse_alter_table_add_columns(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(KeywordAdd));
  context.eat_next_significant_token::<HiveDialect>(); // ADD
  context.eat_if::<HiveDialect>(KeywordColumn); // COLUMNS or COLUMN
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
  }
}

/// Parse `ALTER TABLE ... ADD [IF NOT EXISTS] PARTITION (col=val) [LOCATION '...'] ...`
pub fn parse_alter_table_add_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ADD
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordIf);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordNot);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordExists);
  while context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordLocation) {
      context.eat_next_significant_token::<HiveDialect>(); // LOCATION
      HiveDialect::parse_expression(context);
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AddPartitionClause);
}

/// Parse `ALTER TABLE ... DROP [IF EXISTS] PARTITION (col=val) [RESTRICT|CASCADE]`
pub fn parse_alter_table_drop_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // DROP
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordIf);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordExists);
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordRestrict);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordCascade);
  context
    .builder
    .finish_node(OreqlSyntaxKind::DropPartitionClause);
}

/// Parse `ALTER TABLE ... CHANGE [COLUMN] old_col new_col type`
pub fn parse_alter_table_change_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordChange));
  context.eat_next_significant_token::<HiveDialect>(); // CHANGE
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordColumn);
  HiveDialect::parse_identifier(context); // old col name
  HiveDialect::parse_identifier(context); // new col name
  HiveDialect::parse_data_type(context);
}

/// Parse `ALTER TABLE ... SET LOCATION '/path'`
pub fn parse_alter_table_set_location(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordLocation);
  HiveDialect::parse_expression(context);
}

/// Parse `ALTER TABLE ... SET FILEFORMAT format`
pub fn parse_alter_table_set_fileformat(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordFileformat);
  HiveDialect::parse_identifier(context);
}

/// Parse `ALTER TABLE ... SET SERDE 'class' [WITH SERDEPROPERTIES (...)]`
pub fn parse_alter_table_set_serde(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSet));
  context.eat_next_significant_token::<HiveDialect>(); // SET
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordSerde);
  HiveDialect::parse_expression(context); // serde class name
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordWith) {
    context.eat_next_significant_token::<HiveDialect>(); // WITH
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordSerdeproperties);
    HiveDialect::parse_atom(context); // (key=val, ...)
  }
}

/// Parse `ALTER TABLE ... TOUCH [PARTITION (...)]`
pub fn parse_alter_table_touch(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordTouch));
  context.eat_next_significant_token::<HiveDialect>(); // TOUCH
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
}

/// Parse `ALTER TABLE ... ARCHIVE PARTITION (...)` or `... UNARCHIVE PARTITION (...)`
pub fn parse_alter_table_archive(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<HiveDialect>(); // ARCHIVE or UNARCHIVE
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
}

/// Parse `ALTER TABLE ... ENABLE NO_DROP [CASCADE]` / `... DISABLE NO_DROP`
/// or `ALTER TABLE ... ENABLE OFFLINE` / `... DISABLE OFFLINE`
pub fn parse_alter_table_enable_disable(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<HiveDialect>(); // ENABLE or DISABLE
  // NO_DROP or OFFLINE appear as identifiers since they are not keywords
  if !matches!(
    context.next_significant_kind::<HiveDialect>(),
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon
  ) {
    context.eat_next_significant_token::<HiveDialect>(); // NO_DROP or OFFLINE
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordCascade);
}

/// Parse `ALTER TABLE ... COMPACT 'compaction_type'`
pub fn parse_alter_table_compact(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordCompact));
  context.eat_next_significant_token::<HiveDialect>(); // COMPACT
  HiveDialect::parse_expression(context); // 'major' or 'minor'
}

/// Parse `ALTER TABLE ... NOT SKEWED` or `ALTER TABLE ... NOT STORED AS DIRECTORIES`
pub fn parse_alter_table_not_skewed(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordNot));
  context.eat_next_significant_token::<HiveDialect>(); // NOT
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSkewed) {
    context.eat_next_significant_token::<HiveDialect>(); // SKEWED
  } else if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordStored) {
    context.eat_next_significant_token::<HiveDialect>(); // STORED
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordAs);
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordDirectories);
  }
}

/// Parse `ALTER TABLE ... EXCHANGE PARTITION (...) WITH TABLE other_table`
pub fn parse_alter_table_exchange_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordExchange));
  context.eat_next_significant_token::<HiveDialect>(); // EXCHANGE
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordWith);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
  HiveDialect::parse_name_reference(context); // other table
}

/// Parse `ALTER TABLE ... REPLACE COLUMNS (col_def [, col_def ...])`
pub fn parse_alter_table_replace_columns(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordReplace));
  context.eat_next_significant_token::<HiveDialect>(); // REPLACE
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordColumn); // COLUMNS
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
}
