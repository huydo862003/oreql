use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// Parse MySQL `ALTER TABLE ... CONVERT TO CHARACTER SET charset [COLLATE collation]`
pub fn parse_alter_table_convert_charset(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordConvert));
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
}

/// Parse MySQL `ALTER TABLE ... DROP {FOREIGN KEY | INDEX | KEY} ident`
pub fn parse_alter_table_drop_named(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordDrop));
  context.eat_next_significant_token::<MysqlDialect>(); // DROP
  context.eat_next_significant_token::<MysqlDialect>(); // FOREIGN KEY | INDEX | KEY
  MysqlDialect::parse_identifier(context);
}

/// Parse MySQL `ALTER TABLE ... {MODIFY | CHANGE} [COLUMN] [old_col] col_def [FIRST | AFTER col]`
pub fn parse_alter_table_modify_or_change_column(context: &mut ParserContext<'_>) {
  let is_change = context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordChange);
  context.eat_next_significant_token::<MysqlDialect>(); // MODIFY or CHANGE
  context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordColumn);
  if is_change {
    MysqlDialect::parse_identifier(context);
  }
  MysqlDialect::parse_cta_column_definition(context);
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordFirst) {
    context.eat_next_significant_token::<MysqlDialect>();
  } else if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordAfter) {
    MysqlDialect::parse_identifier(context);
  }
}
