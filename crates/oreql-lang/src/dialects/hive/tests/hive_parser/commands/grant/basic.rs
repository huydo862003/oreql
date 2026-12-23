use super::*;

#[test]
fn hive__grant__select_on_table__should_parse() {
  assert_tree!(
    HiveDialect,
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
fn hive__grant__all_on_table__should_parse() {
  assert_tree!(
    HiveDialect,
    "GRANT ALL ON t TO username",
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
      (Identifier "username"))))"#
  );
}

#[test]
fn hive__grant__multiple_privileges__should_parse() {
  assert_tree!(
    HiveDialect,
    "GRANT SELECT, INSERT ON t TO username",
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
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}
