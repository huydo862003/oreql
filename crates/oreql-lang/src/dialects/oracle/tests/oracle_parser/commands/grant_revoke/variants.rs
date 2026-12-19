use super::*;

#[test]
fn oracle__grant__column_privileges_with_grant_option__should_parse() {
  assert_tree!(
    OracleDialect,
    "GRANT SELECT (id, name) ON emp TO alice WITH GRANT OPTION",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")
      (RParen ")")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (TableReference
      (Whitespace " ")
      (Identifier "emp")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice")))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordOption "OPTION"))"#
  );
}
