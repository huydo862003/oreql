use super::*;

#[test]
fn redshift__grant__usage_on_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT USAGE ON SCHEMA myschema TO user1",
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
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__temporary_on_database__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT TEMPORARY ON DATABASE mydb TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordTemporary "TEMPORARY")))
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
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__connect_on_database__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT CONNECT ON DATABASE mydb TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "CONNECT")))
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
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__create_on_database__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT CREATE ON DATABASE mydb TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordCreate "CREATE")))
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
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__create_on_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT CREATE ON SCHEMA myschema TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordCreate "CREATE")))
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
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__usage_on_language__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT USAGE ON LANGUAGE plpgsql TO alice",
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
    (KeywordLanguage "LANGUAGE")
    (Whitespace " ")
    (Identifier "plpgsql"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

#[test]
fn redshift__grant__usage_on_external_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT USAGE ON SCHEMA ext_schema TO user1",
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
    (Identifier "ext_schema"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}
