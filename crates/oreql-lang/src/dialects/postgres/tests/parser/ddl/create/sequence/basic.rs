use super::*;

/// CREATE SEQUENCE with a name
#[test]
fn postgres__create_sequence__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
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

/// CREATE SEQUENCE IF NOT EXISTS
#[test]
fn postgres__create_sequence__if_not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__create_sequence__with_start__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SEQUENCE seq START WITH 1 INCREMENT BY 1",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
