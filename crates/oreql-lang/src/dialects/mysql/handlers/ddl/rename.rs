use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse MySQL `RENAME {TABLE | TABLES} t1 TO t1_old [, t2 TO t2_new ...]`
pub fn parse_rename_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordRename));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // RENAME
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::KeywordTable,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TABLE" },
  );
  loop {
    MysqlDialect::parse_name_reference(context);
    context.expect::<MysqlDialect>(
      OreqlSyntaxKind::KeywordTo,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
    );
    MysqlDialect::parse_name_reference(context);
    if !context.eat_if::<MysqlDialect>(OreqlSyntaxKind::Comma) {
      break;
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::RenameTableStatement);
}
