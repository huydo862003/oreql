use super::*;

/// Multiple privileges on table
#[test]
fn base__grant__multi_privilege__should_parse() {
  assert_tree!(
    "GRANT SELECT, INSERT, UPDATE ON t TO user1",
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
      (Identifier "user1"))))"#
  );
}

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
    (Whitespace " ")
    (Identifier "t"))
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

/// GRANT EXECUTE ON FUNCTION - ISO SQL T321 privilege for routines
#[test]
fn base__grant__execute_on_function__should_parse() {
  assert_tree!(
    "GRANT EXECUTE ON FUNCTION calc TO user1",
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
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "calc"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

/// GRANT USAGE ON SEQUENCE - ISO SQL privilege for sequences
#[test]
fn base__grant__usage_on_sequence__should_parse() {
  assert_tree!(
    "GRANT USAGE ON SEQUENCE seq TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordUsage "USAGE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordSequence "SEQUENCE")
    (Whitespace " ")
    (Identifier "seq"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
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
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (String "'alice'")
      (At "@")
      (String "'localhost'")))
  (WithGrantOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}

/// GRANT USAGE ON SCHEMA - ISO SQL F031-16 schema privilege
#[test]
fn base__grant__usage_on_schema__should_parse() {
  assert_tree!(
    "GRANT USAGE ON SCHEMA myschema TO alice",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordUsage "USAGE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

/// GRANT REFERENCES on table column - ISO SQL F031-18 referential privilege
#[test]
fn base__grant__references_on_column__should_parse() {
  assert_tree!(
    "GRANT REFERENCES (id) ON TABLE t TO alice",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}
