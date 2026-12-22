use super::*;

/// Oracle CREATE SYNONYM with schema-qualified target
#[test]
fn oracle__create_synonym__schema_qualified__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE SYNONYM syn FOR schema1.table1",
    r#"(CreateSynonymStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (Whitespace " ")
  (Identifier "syn")
  (Whitespace " ")
  (KeywordFor "FOR")
  (DotExpression
    (Whitespace " ")
    (Identifier "schema1")
    (Dot ".")
    (Identifier "table1")))"#
  );
}

/// Oracle CREATE SYNONYM
#[test]
fn oracle__create_synonym__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE SYNONYM s FOR t",
    r#"(CreateSynonymStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
