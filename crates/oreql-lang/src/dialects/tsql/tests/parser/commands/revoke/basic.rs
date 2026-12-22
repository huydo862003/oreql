use super::*;

#[test]
fn tsql__revoke__all_on_table__should_parse() {
  assert_tree!(
    TsqlDialect,
    "REVOKE ALL ON t FROM guest",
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
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "guest"))))"#,
    vec![]
  );
}
