use super::*;

/// DROP SEQUENCE basic
#[test]
fn postgres__drop_sequence__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__drop_sequence__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP SEQUENCE IF EXISTS seq CASCADE",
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
  (Identifier "seq")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
