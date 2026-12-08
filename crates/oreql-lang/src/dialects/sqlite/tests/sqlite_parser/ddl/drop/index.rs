use super::*;

/// DROP INDEX removes an index
#[test]
fn drop_index() {
  assert_tree!(
    SqliteDialect,
    "DROP INDEX idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "idx")))"#
  );
}

/* if exists */

/// DROP INDEX with IF EXISTS
#[test]
fn if_exists() {
  assert_tree!(
    SqliteDialect,
    "DROP INDEX IF EXISTS idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (TableReference
    (Whitespace " ")
    (Identifier "idx")))"#
  );
}
