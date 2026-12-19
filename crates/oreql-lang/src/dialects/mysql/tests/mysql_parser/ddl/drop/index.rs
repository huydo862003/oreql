use super::*;

/// DROP INDEX removes an index
#[test]
fn mysql__drop_index() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__drop_index_if_exists() {
  assert_tree!(
    MysqlDialect,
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
  (TableReference
    (Whitespace " ")
    (Identifier "idx")))"#
  );
}
