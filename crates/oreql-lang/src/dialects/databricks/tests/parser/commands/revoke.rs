use super::*;

/// DatabricksDialect supports REVOKE for access control
#[test]
fn databricks__commands__revoke__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "REVOKE SELECT ON t FROM username",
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
      (Identifier "username"))))"#
  );
}
