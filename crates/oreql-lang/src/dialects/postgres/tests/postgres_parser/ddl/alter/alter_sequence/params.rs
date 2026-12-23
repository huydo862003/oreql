use super::*;

#[test]
fn postgres__alter_sequence__increment_by__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE seq1 INCREMENT BY 5",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSequenceIncrementByClause
    (Whitespace " ")
    (KeywordIncrement "INCREMENT")
    (Whitespace " ")
    (KeywordBy "BY")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}

#[test]
fn postgres__alter_sequence__restart_with__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE seq1 RESTART WITH 100",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSequenceRestartClause
    (Whitespace " ")
    (KeywordRestart "RESTART")
    (Whitespace " ")
    (KeywordWith "WITH")
    (NumberLiteral
      (Whitespace " ")
      (Number "100"))))"#
  );
}
