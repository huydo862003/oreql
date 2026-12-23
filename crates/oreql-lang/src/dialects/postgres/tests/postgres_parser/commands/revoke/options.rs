use super::*;

#[test]
fn postgres__revoke__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REVOKE SELECT ON t FROM username CASCADE",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn postgres__revoke__restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REVOKE SELECT ON t FROM username RESTRICT",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn postgres__revoke__grant_option_for__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REVOKE GRANT OPTION FOR SELECT ON SCHEMA myschema FROM username CASCADE",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordOption "OPTION")
  (Whitespace " ")
  (KeywordFor "FOR")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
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
      (Identifier "username")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn postgres__revoke__grant_option_for_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REVOKE GRANT OPTION FOR SELECT ON emp FROM alice CASCADE",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordOption "OPTION")
  (Whitespace " ")
  (KeywordFor "FOR")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
