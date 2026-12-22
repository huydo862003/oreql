use super::*;

#[test]
fn tsql__grant_select__should_parse() {
  assert_tree!(
    TsqlDialect,
    "GRANT SELECT ON dbo.t TO app_user",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (DotExpression
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "t")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "app_user"))))"#
  );
}

#[test]
fn tsql__revoke__should_parse() {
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
