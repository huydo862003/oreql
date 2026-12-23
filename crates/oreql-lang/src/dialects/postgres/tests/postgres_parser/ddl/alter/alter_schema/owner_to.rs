use super::*;

#[test]
fn postgres__alter_schema__owner_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SCHEMA public OWNER TO alice",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (KeywordPublic "public")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
