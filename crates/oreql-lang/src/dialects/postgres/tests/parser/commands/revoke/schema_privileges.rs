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
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}

#[test]
fn postgres__revoke__schema_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REVOKE ALL ON SCHEMA myschema FROM user1",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordAll "ALL")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn postgres__revoke__schema_multiple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REVOKE CREATE, USAGE ON SCHEMA s1, s2 FROM PUBLIC",
    r#"(ErrorNode
  (Comma ",")
  (Whitespace " ")
  (Identifier "s2")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordPublic "PUBLIC"))"#
  );
}
