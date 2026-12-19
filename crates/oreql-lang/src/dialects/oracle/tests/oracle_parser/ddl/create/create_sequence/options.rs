use super::*;

#[test]
fn oracle__create_sequence__options__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE SEQUENCE seq1 START WITH 1 INCREMENT BY 1 NOCACHE NOCYCLE",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "seq1"))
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
  (KeywordNocache "NOCACHE")
  (Whitespace " ")
  (KeywordNocycle "NOCYCLE"))"#
  );
}
