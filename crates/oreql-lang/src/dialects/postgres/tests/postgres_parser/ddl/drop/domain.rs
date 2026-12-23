use super::*;

#[test]
fn postgres__drop_domain__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DOMAIN IF EXISTS us_postal_code",
    r#"(DropDomainStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "us_postal_code"))"#
  );
}
