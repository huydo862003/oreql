use super::*;

#[test]
fn hive__drop_index__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP INDEX idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

#[test]
fn hive__drop_index__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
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
