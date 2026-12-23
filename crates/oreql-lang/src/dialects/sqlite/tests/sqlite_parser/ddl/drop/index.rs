use super::*;

/// DROP INDEX removes an index
#[test]
fn sqlite__drop_index__basic__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP INDEX idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

/* if exists */

/// DROP INDEX with IF EXISTS
#[test]
fn sqlite__drop_index__if_exists__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP INDEX IF EXISTS idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}
