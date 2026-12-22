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

#[test]
fn tsql__commands__security__deny_stmt__schema_qualified__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DENY EXECUTE ON dbo.usp_proc TO guest",
    r#"(DenyStatement
  (KeywordDeny "DENY")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordExecute "EXECUTE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (DotExpression
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "usp_proc")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "guest"))))"#
  );
}
