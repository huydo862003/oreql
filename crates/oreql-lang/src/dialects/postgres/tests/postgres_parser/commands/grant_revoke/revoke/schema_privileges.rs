use super::*;

#[test]
fn postgres__revoke__usage_on_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REVOKE USAGE ON SCHEMA myschema FROM username",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordUsage "USAGE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (SchemaReference
      (Whitespace " ")
      (Identifier "myschema")))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}
