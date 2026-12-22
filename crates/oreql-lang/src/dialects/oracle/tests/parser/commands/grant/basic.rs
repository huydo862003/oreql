use super::*;

#[test]
fn oracle__grant__all_on_table__should_parse() {
  assert_tree!(
    OracleDialect,
    "GRANT ALL ON t TO admin",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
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
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "admin"))))"#,
    vec![]
  );
}
