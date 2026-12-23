use super::*;

#[test]
fn tsql__commands__deny_select__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DENY SELECT ON dbo.t TO public",
    r#"(DenyStatement
  (KeywordDeny "DENY")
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
      (KeywordPublic "public"))))"#
  );
}
