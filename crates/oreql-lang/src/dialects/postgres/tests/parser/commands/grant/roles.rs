use super::*;

#[test]
fn postgres__grant__role__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT readonly TO alice, bob",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "readonly")))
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
fn postgres__grant__role_multiple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT admin, readonly TO user1, user2",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "admin"))
    (Comma ",")
    (Privilege
      (Whitespace " ")
      (Identifier "readonly")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))
    (Comma ",")
    (Grantee
      (Whitespace " ")
      (Identifier "user2"))))"#
  );
}

#[test]
fn postgres__grant__role_with_admin__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT admin TO user1 WITH ADMIN OPTION",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "ADMIN")
  (Whitespace " ")
  (KeywordOption "OPTION"))"#
  );
}
