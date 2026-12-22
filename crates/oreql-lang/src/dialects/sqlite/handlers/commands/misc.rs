use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::SqliteDialect;

/// [Backbone handler] Parse `COMMIT [TRANSACTION|WORK]` or `END [TRANSACTION]`
///
/// SQLite treats `END` as an alias for `COMMIT`: both close the current transaction
pub fn parse_sqlite_commit(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(matches!(
    context.next_significant_kind::<SqliteDialect>(),
    OreqlSyntaxKind::KeywordCommit | OreqlSyntaxKind::KeywordEnd
  ));
  context.eat_next_significant_token::<SqliteDialect>(); // COMMIT or END
  // Optional TRANSACTION or WORK filler
  if matches!(
    context.next_significant_kind::<SqliteDialect>(),
    OreqlSyntaxKind::KeywordTransaction | OreqlSyntaxKind::KeywordWork
  ) {
    context.eat_next_significant_token::<SqliteDialect>();
  }
  SqliteDialect::parse_commit_post_keyword(context);
  context.builder.finish_node(CommitStatement);
}

/// [Backbone handler] Parse `PRAGMA [schema.]name [= value | (value)]`
pub fn parse_sqlite_pragma_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<SqliteDialect>(KeywordPragma));
  context.eat_next_significant_token::<SqliteDialect>(); // PRAGMA
  let kind = context.next_significant_kind::<SqliteDialect>();
  if !matches!(
    kind,
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
  ) {
    let expr_config = ExpressionConfig::from_dialect::<SqliteDialect>();
    context.parse_expression_binding_power::<SqliteDialect>(&expr_config, 41);
    if context.eat_if::<SqliteDialect>(Eq) {
      SqliteDialect::parse_expression(context);
    }
  }
  context.builder.finish_node(PragmaStatement);
}
