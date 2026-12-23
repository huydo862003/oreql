use super::*;

#[test]
fn base__create_sequence__basic__should_parse() {
  assert_tree!(
    "CREATE SEQUENCE s",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

#[test]
fn base__create_sequence__if_not_exists__should_parse() {
  assert_tree!(
    "CREATE SEQUENCE IF NOT EXISTS s",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

#[test]
fn base__create_sequence__with_start_value__should_parse() {
  assert_tree!(
    "CREATE SEQUENCE s START WITH 1",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
