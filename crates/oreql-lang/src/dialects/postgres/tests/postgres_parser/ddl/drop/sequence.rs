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
  (TableReference
    (Whitespace " ")
    (Identifier "s")))"#
  );
}

/// DROP SEQUENCE IF EXISTS CASCADE
#[test]
fn postgres__drop_sequence__if_exists_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP SEQUENCE IF EXISTS s CASCADE",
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
    (Identifier "s"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
