use super::*;

#[test]
fn oracle__revoke__all_on_table__should_parse() {
  assert_tree!(
    OracleDialect,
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
