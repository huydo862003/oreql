use super::*;

/// ALTER DOMAIN: change owning schema
#[test]
fn postgres__alter_domain__set_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DOMAIN my_type SET SCHEMA public",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "my_type")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordPublic "public")))"#
  );
}
