use super::*;

#[test]
fn redshift__drop_sequence__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__drop_sequence__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__drop_sequence__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP SEQUENCE myschema.s",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "s")))"#
  );
}
