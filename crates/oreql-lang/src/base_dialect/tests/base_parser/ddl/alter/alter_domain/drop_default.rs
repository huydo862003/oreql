use super::*;

/// ALTER DOMAIN: drop default value
#[test]
fn base__alter_domain__drop_default__should_parse() {
  assert_tree!(
    "ALTER DOMAIN rating_type DROP DEFAULT",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating_type")
  (AlterDomainDropDefaultClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordDefault "DEFAULT")))"#
  );
}
