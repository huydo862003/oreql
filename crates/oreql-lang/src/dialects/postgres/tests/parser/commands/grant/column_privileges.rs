use super::*;

#[test]
fn postgres__grant__column_privileges_with_grant_option__should_parse() {
  assert_tree!(
    PostgresDialect,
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
  (WithGrantOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}

#[test]
fn postgres__grant__column_multiple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT SELECT (a, b, c) ON t TO user1",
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
      (Comma ",")
      (Whitespace " ")
      (Identifier "c")
      (RParen ")")))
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
      (Identifier "user1"))))"#
  );
}

#[test]
fn postgres__grant__column_insert__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT INSERT (name, email) ON t TO PUBLIC",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordInsert "INSERT")
      (Whitespace " ")
      (LParen "(")
      (Identifier "name")
      (Comma ",")
      (Whitespace " ")
      (Identifier "email")
      (RParen ")")))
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
      (KeywordPublic "PUBLIC"))))"#
  );
}
