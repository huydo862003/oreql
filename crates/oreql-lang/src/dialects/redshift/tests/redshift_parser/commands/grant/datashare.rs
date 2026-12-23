use super::*;

#[test]
fn redshift__grant__usage_on_datashare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT USAGE ON DATASHARE myshare TO NAMESPACE 'abc123'",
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
    (KeywordDatashare "DATASHARE")
    (Whitespace " ")
    (Identifier "myshare"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "NAMESPACE")
      (Whitespace " ")
      (String "'abc123'"))))"#
  );
}
