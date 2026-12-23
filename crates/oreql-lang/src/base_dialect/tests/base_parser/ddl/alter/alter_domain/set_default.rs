use super::*;

/// ALTER DOMAIN: set default value (SQL standard DDL, ISO 9075)
#[test]
fn base__alter_domain__set_default__should_parse() {
  assert_tree!(
    "ALTER DOMAIN rating_type SET DEFAULT 0",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating_type")
  (AlterDomainSetDefaultClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))))"#
  );
}
