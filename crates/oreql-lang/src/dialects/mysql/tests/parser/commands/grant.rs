use super::*;

/// GRANT SELECT ON table TO user
#[test]
fn mysql__grant__select_on_table__should_parse() {
  assert_tree!(
    MysqlDialect,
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

/// GRANT ALL ON table TO user
#[test]
fn mysql__grant__all_on_table__should_parse() {
  assert_tree!(
    MysqlDialect,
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

/// GRANT multiple privileges
#[test]
fn mysql__grant__multiple_privileges__should_parse() {
  assert_tree!(
    MysqlDialect,
    "GRANT SELECT, INSERT, UPDATE ON t TO username",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT"))
    (Comma ",")
    (Privilege
      (Whitespace " ")
      (KeywordInsert "INSERT"))
    (Comma ",")
    (Privilege
      (Whitespace " ")
      (KeywordUpdate "UPDATE")))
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

/// GRANT ALL ON DATABASE
#[test]
fn mysql__grant__all_on_database__should_parse() {
  assert_tree!(
    MysqlDialect,
    "GRANT ALL ON DATABASE mydb TO alice",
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
    (KeywordDatabase "DATABASE")
    (Whitespace " ")
    (Identifier "mydb"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

/// GRANT with WITH GRANT OPTION
#[test]
fn mysql__grant__with_grant_option__should_parse() {
  assert_tree!(
    MysqlDialect,
    "GRANT SELECT ON t TO username WITH GRANT OPTION",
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
      (Identifier "username")))
  (WithGrantOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}
