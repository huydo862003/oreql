use super::*;

#[test]
fn sqlite__reindex__table_only__should_parse() {
  assert_tree!(
    SqliteDialect,
    "REINDEX main.users",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (DotExpression
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "users")))"#
  );
}

#[test]
fn sqlite__reindex__bare__should_parse() {
  assert_tree!(
    SqliteDialect,
    "REINDEX",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX"))"#
  );
}
