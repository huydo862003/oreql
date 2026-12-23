use super::*;

#[test]
fn oracle__drop_synonym__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP SYNONYM s",
    r#"(DropSynonymStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

#[test]
fn oracle__drop_synonym__public__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP PUBLIC SYNONYM s",
    r#"(DropSynonymStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordPublic "PUBLIC")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}
