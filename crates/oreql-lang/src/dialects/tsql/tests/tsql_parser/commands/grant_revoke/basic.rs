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
    (TableReference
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
