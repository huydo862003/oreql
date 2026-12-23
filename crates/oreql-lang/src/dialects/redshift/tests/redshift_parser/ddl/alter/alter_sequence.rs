use super::*;

#[test]
fn redshift__alter_sequence__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER SEQUENCE s",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

#[test]
fn redshift__alter_sequence__restart_with__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER SEQUENCE s RESTART WITH 100",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s")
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

#[test]
fn redshift__alter_sequence__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER SEQUENCE myschema.s",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "s")))"#
  );
}
