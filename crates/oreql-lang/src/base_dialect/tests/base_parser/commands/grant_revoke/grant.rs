use super::*;

#[test]
fn base__grant__all_on_table__should_parse() {
  assert_tree!(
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
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "admin"))))"#
  );
}

#[test]
fn base__grant__role_to_multiple_users__should_parse() {
  assert_tree!(
    "GRANT analyst TO alice, bob",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "analyst")))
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
fn base__grant__column_privileges_with_grant_option__should_parse() {
  assert_tree!(
    "GRANT SELECT (a, b) ON TABLE t TO 'alice'@'localhost' WITH GRANT OPTION",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (String "'alice'")
      (At "@")
      (String "'localhost'")))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordOption "OPTION"))"#
  );
}
