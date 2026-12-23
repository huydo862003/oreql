use super::*;

/// ALTER DOMAIN: add NOT NULL constraint
#[test]
fn base__alter_domain__set_not_null__should_parse() {
  assert_tree!(
    "ALTER DOMAIN positive_int SET NOT NULL",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "positive_int")
  (AlterDomainSetNotNullClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
