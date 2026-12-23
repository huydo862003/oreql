use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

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
