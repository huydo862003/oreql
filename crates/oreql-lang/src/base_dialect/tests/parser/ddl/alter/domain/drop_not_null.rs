use super::*;

/// ALTER DOMAIN: drop NOT NULL constraint
#[test]
fn base__alter_domain__drop_not_null__should_parse() {
  assert_tree!(
    "ALTER DOMAIN positive_int DROP NOT NULL",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "positive_int")
  (AlterDomainDropNotNullClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
