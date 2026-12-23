use super::*;

#[test]
fn redshift__create_sequence__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__create_sequence__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE SEQUENCE myschema.s",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "s")))"#
  );
}

#[test]
fn redshift__create_sequence__with_options__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE SEQUENCE s START 1 INCREMENT 1 MAXVALUE 1000 MINVALUE 1 CYCLE",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordStart "START")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordMaxvalue "MAXVALUE")
  (NumberLiteral
    (Whitespace " ")
    (Number "1000"))
  (Whitespace " ")
  (KeywordMinvalue "MINVALUE")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordCycle "CYCLE"))"#
  );
}

#[test]
fn redshift__create_sequence__if_not_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
