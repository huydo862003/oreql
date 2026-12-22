use super::*;

#[test]
fn base__drop_sequence__basic__should_parse() {
  assert_tree!(
    "DROP SEQUENCE s",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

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
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

#[test]
fn base__drop_sequence__cascade__should_parse() {
  assert_tree!(
    "DROP SEQUENCE order_seq CASCADE",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "order_seq")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
