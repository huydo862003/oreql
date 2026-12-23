use super::*;

#[test]
fn postgres__grant__usage_on_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT USAGE ON SCHEMA myschema TO username",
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
      (Identifier "username"))))"#
  );
}

#[test]
fn postgres__grant__execute_on_function__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT EXECUTE ON FUNCTION myfunc TO username",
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
    (Identifier "myfunc"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}

#[test]
fn postgres__grant__on_sequence__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT USAGE ON SEQUENCE myseq TO username",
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
    (Identifier "myseq"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}

#[test]
fn postgres__grant__usage_on_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "GRANT USAGE ON TYPE mytype TO username",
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
    (KeywordType "TYPE")
    (Whitespace " ")
    (Identifier "mytype"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}
