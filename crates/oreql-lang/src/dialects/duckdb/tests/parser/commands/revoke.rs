use super::*;

#[test]
fn duckdb__revoke__select__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "REVOKE SELECT ON t FROM alice",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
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
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

#[test]
fn duckdb__revoke__all_views_in_schema__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "REVOKE SELECT ON ALL VIEWS IN SCHEMA myschema FROM carol",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordViews "VIEWS")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "carol"))))"#
  );
}

#[test]
fn duckdb__revoke__on_table__cascade__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "REVOKE INSERT ON TABLE t FROM dave CASCADE",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordInsert "INSERT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "dave")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn duckdb__revoke__multi_privilege__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "REVOKE SELECT, INSERT ON t FROM alice",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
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
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}
