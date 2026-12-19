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
    (SchemaReference
      (Whitespace " ")
      (Identifier "myschema")))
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
    (FunctionReference
      (Whitespace " ")
      (Identifier "myfunc")))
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
    (TableReference
      (Whitespace " ")
      (Identifier "myseq")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "username"))))"#
  );
}
