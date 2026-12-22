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

#[test]
fn postgres__alter_schema__owner_to__current_user__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SCHEMA myschema OWNER TO CURRENT_USER",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordCurrentUser "CURRENT_USER")))"#
  );
}

#[test]
fn postgres__alter_schema__owner_to__session_user__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SCHEMA myschema OWNER TO SESSION_USER",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordSessionUser "SESSION_USER")))"#
  );
}
