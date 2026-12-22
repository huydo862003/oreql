use super::*;

/// Oracle CREATE SEQUENCE with options
#[test]
fn oracle__create_sequence__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE SEQUENCE seq START WITH 1 INCREMENT BY 1 NOCACHE",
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
    (Number "1"))
  (Whitespace " ")
  (KeywordNocache "NOCACHE"))"#
  );
}
