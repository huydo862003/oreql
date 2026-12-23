use super::*;

#[test]
fn duckdb__grant__select__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT SELECT ON t TO alice",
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
      (Identifier "alice"))))"#
  );
}

#[test]
fn duckdb__grant__all__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT ALL ON ALL TABLES IN SCHEMA public TO alice",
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
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordTables "TABLES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordPublic "public"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

#[test]
fn duckdb__grant__all_sequences_in_schema__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT USAGE ON ALL SEQUENCES IN SCHEMA myschema TO bob",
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
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordSequences "SEQUENCES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "bob"))))"#
  );
}

#[test]
fn duckdb__grant__on_database__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT SELECT ON DATABASE mydb TO alice",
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

#[test]
fn duckdb__grant__on_schema__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT USAGE ON SCHEMA public TO bob",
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
    (KeywordPublic "public"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "bob"))))"#
  );
}

#[test]
fn duckdb__grant__on_function__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT EXECUTE ON FUNCTION myfunc TO alice",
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
      (Identifier "alice"))))"#
  );
}

#[test]
fn duckdb__grant__on_type__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT USAGE ON TYPE mytype TO alice",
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
      (Identifier "alice"))))"#
  );
}

#[test]
fn duckdb__grant__all_functions_in_schema__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA myschema TO bob",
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
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordFunctions "FUNCTIONS")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "bob"))))"#
  );
}
