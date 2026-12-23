use super::*;

#[test]
fn tsql__revoke__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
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
