use super::*;

#[test]
fn oracle__grant__select_on_table__should_parse() {
  assert_tree!(
    OracleDialect,
    "GRANT SELECT ON t TO username",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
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
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}

#[test]
fn oracle__grant__multiple_privileges_multiple_grantees__should_parse() {
  assert_tree!(
    OracleDialect,
    "GRANT SELECT, INSERT ON emp TO alice, bob",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT"))
    (Comma ",")
    (Privilege
      (Whitespace " ")
      (KeywordInsert "INSERT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))
    (Comma ",")
    (Grantee
      (Whitespace " ")
      (Identifier "bob"))))"#
  );
}

#[test]
fn oracle__grant__execute_on_procedure__should_parse() {
  assert_tree!(
    OracleDialect,
    "GRANT EXECUTE ON PROCEDURE pkg.my_proc TO alice",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordExecute "EXECUTE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordProcedure "PROCEDURE")
    (DotExpression
      (Whitespace " ")
      (Identifier "pkg")
      (Dot ".")
      (Identifier "my_proc")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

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
    (Whitespace " ")
    (Identifier "emp"))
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
