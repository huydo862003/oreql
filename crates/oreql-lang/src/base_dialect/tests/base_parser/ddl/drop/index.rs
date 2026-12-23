use super::*;

#[test]
fn base__drop_index__basic__should_parse() {
  assert_tree!(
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
fn base__drop_index__if_exists__should_parse() {
  assert_tree!(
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
