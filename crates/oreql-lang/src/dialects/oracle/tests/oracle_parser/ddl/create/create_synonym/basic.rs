use super::*;

#[test]
fn oracle__create_synonym__public_for__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE PUBLIC SYNONYM syn_t FOR hr.employees",
    r#"(CreateSynonymStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPublic "PUBLIC")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (Whitespace " ")
  (Identifier "syn_t")
  (Whitespace " ")
  (KeywordFor "FOR")
  (DotExpression
    (Whitespace " ")
    (Identifier "hr")
    (Dot ".")
    (Identifier "employees")))"#
  );
}

#[test]
fn oracle__create_synonym__private__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE SYNONYM syn_emp FOR emp",
    r#"(CreateSynonymStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (Whitespace " ")
  (Identifier "syn_emp")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "emp"))"#
  );
}
