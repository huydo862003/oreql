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
