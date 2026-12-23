use super::*;

#[test]
fn tsql__alter_sequence__restart__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER SEQUENCE dbo.seq1 RESTART WITH 1",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "seq1"))
  (AlterSequenceRestartClause
    (Whitespace " ")
    (KeywordRestart "RESTART")
    (Whitespace " ")
    (KeywordWith "WITH")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}
