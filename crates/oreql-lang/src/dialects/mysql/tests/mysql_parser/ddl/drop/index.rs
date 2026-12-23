use super::*;

/// DROP INDEX removes an index
#[test]
fn mysql__drop_index__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__drop_index__if_exists__should_parse() {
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
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}
