use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// Parse a single MySQL partition definition: `PARTITION name [VALUES LESS THAN (expr) | VALUES IN (...)]`
fn parse_mysql_partition_definition(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // PARTITION
  MysqlDialect::parse_identifier(context); // partition name
  // VALUES LESS THAN (expr) | VALUES IN (expr_list) | VALUES IN (MAXVALUE)
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordValues) {
    context.eat_next_significant_token::<MysqlDialect>(); // VALUES
    // LESS THAN or IN: both are identifiers/keywords
    context.eat_next_significant_token::<MysqlDialect>(); // LESS or IN
    // THAN (not a keyword) or IN already consumed above; eat THAN as identifier if not at (
    if !context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen) {
      context.eat_next_significant_token::<MysqlDialect>(); // THAN or other identifier
    }
    if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen) {
      context.parse_parenthesized_expression_list::<MysqlDialect>();
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlPartitionDefinition);
}

/// [Dispatch handler] Parse MySQL `ALTER TABLE ... ADD PARTITION (partition_definition [, ...])`
pub fn parse_alter_table_add_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // ADD
  context.eat_next_significant_token::<MysqlDialect>(); // PARTITION
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<MysqlDialect>(); // (
    while context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordPartition) {
      parse_mysql_partition_definition(context);
      if !context.eat_if::<MysqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.expect::<MysqlDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlAlterAddPartitionClause);
}

/// [Dispatch handler] Parse MySQL `ALTER TABLE ... CONVERT TO CHARACTER SET charset [COLLATE collation]`
pub fn parse_alter_table_convert_charset(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordConvert));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // CONVERT
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::KeywordTo,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
  );
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::KeywordCharacterSet,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "CHARACTER SET",
    },
  );
  MysqlDialect::parse_identifier(context);
  if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordCollate) {
    MysqlDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlAlterConvertCharsetClause);
}

/// [Dispatch handler] Parse MySQL `ALTER TABLE ... DROP FOREIGN KEY name`
pub fn parse_alter_table_drop_foreign_key(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // DROP
  context.eat_next_significant_token::<MysqlDialect>(); // FOREIGN KEY
  MysqlDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlAlterDropForeignKeyClause);
}

/// [Dispatch handler] Parse MySQL `ALTER TABLE ... DROP {INDEX | KEY} name`
pub fn parse_alter_table_drop_index(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // DROP
  context.eat_next_significant_token::<MysqlDialect>(); // INDEX or KEY
  MysqlDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlAlterDropIndexClause);
}

/// [Dispatch handler] Parse MySQL `ALTER TABLE ... DROP PRIMARY KEY`
pub fn parse_alter_table_drop_primary_key(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // DROP
  context.eat_next_significant_token::<MysqlDialect>(); // PRIMARY KEY
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlAlterDropPrimaryKeyClause);
}

/// [Dispatch handler] Parse MySQL `ALTER TABLE ... MODIFY [COLUMN] col_def [FIRST | AFTER col]`
pub fn parse_alter_table_modify_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // MODIFY
  context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordColumn);
  MysqlDialect::parse_cta_column_definition(context);
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordFirst) {
    context.eat_next_significant_token::<MysqlDialect>();
  } else if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordAfter) {
    MysqlDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlAlterModifyColumnClause);
}

/// [Dispatch handler] Parse MySQL `ALTER TABLE ... CHANGE [COLUMN] old_col col_def [FIRST | AFTER col]`
pub fn parse_alter_table_change_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordChange));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // CHANGE
  context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordColumn);
  MysqlDialect::parse_identifier(context); // old col name
  MysqlDialect::parse_cta_column_definition(context);
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordFirst) {
    context.eat_next_significant_token::<MysqlDialect>();
  } else if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordAfter) {
    MysqlDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MysqlAlterChangeColumnClause);
}
