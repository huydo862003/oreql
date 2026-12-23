use super::*;

#[test]
fn redshift__revoke__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE SELECT ON t FROM user1",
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
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__revoke__cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE SELECT ON t FROM user1 CASCADE",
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
      (Identifier "user1")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn redshift__revoke__restrict__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE SELECT ON t FROM user1 RESTRICT",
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
      (Identifier "user1")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn redshift__revoke__role__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE ROLE admin FROM user1",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "admin")))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__revoke__grant_option_for__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE GRANT OPTION FOR SELECT ON t FROM user1",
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
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__revoke__all_on_all_tables_in_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE ALL ON ALL TABLES IN SCHEMA myschema FROM alice",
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
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordTables "TABLES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

#[test]
fn redshift__revoke__with_grant_option_for__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE GRANT OPTION FOR SELECT ON TABLE t FROM alice",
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
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

#[test]
fn redshift__revoke__role_from_role__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE ROLE admin FROM ROLE manager",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "admin")))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (KeywordRole "ROLE")
      (Whitespace " ")
      (Identifier "manager"))))"#
  );
}

#[test]
fn redshift__revoke__usage_on_external_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE USAGE ON SCHEMA ext_schema FROM user1",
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
    (Identifier "ext_schema"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}
