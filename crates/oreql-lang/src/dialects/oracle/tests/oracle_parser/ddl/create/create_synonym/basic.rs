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
  (TableReference
    (Whitespace " ")
    (Identifier "syn_t"))
  (Whitespace " ")
  (KeywordFor "FOR")
  (TableReference
    (Whitespace " ")
    (Identifier "hr")
    (Dot ".")
    (Identifier "employees")))"#
  );
}
