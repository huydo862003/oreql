use super::*;

#[test]
fn base__drop_sequence__with_if_exists__should_parse() {
  assert_tree!(
    "DROP SEQUENCE IF EXISTS s",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "s")))"#
  );
}
