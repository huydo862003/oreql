use super::*;

#[test]
fn base__drop_index__should_parse() {
  assert_tree!(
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
