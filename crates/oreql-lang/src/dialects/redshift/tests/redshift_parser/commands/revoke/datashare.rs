use super::*;

#[test]
fn redshift__revoke__usage_on_datashare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE USAGE ON DATASHARE myshare FROM NAMESPACE 'abc123'",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordUsage "USAGE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordDatashare "DATASHARE")
    (Whitespace " ")
    (Identifier "myshare"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "NAMESPACE")
      (Whitespace " ")
      (String "'abc123'"))))"#
  );
}
