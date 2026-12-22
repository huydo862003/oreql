use super::*;

/// SnowflakeDialect supports GRANT for access control
#[test]
fn snowflake__commands__grant__should_parse() {
  assert_tree!(
    SnowflakeDialect,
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

/// Snowflake GRANT priv ON TABLE t TO ROLE r WITH GRANT OPTION
#[test]
fn snowflake__commands__grant__with_grant_option__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "GRANT SELECT ON TABLE t TO ROLE r WITH GRANT OPTION",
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
      (KeywordRole "ROLE")
      (Whitespace " ")
      (Identifier "r")))
  (WithGrantOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}

/// Snowflake GRANT priv TO SHARE: share-based grantee
#[test]
fn snowflake__commands__grant__to_share__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "GRANT SELECT ON TABLE t TO SHARE my_share",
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
      (KeywordShare "SHARE")
      (Whitespace " ")
      (Identifier "my_share"))))"#
  );
}
