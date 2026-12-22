use super::*;

/// BigQuery supports GRANT for access control
#[test]
fn bigquery__commands__grant__should_parse() {
  assert_tree!(
    BigqueryDialect,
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

/// BigQuery GRANT to IAM string grantee (specialGroup / serviceAccount)
#[test]
fn bigquery__grant__iam_string_grantee__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "GRANT SELECT ON TABLE t TO 'specialGroup:projectOwners'",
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
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (String "'specialGroup:projectOwners'"))))"#
  );
}
