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

#[test]
fn redshift__revoke__share_on_datashare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE SHARE ON DATASHARE myshare FROM NAMESPACE 'ns456'",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "SHARE")))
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
      (String "'ns456'"))))"#
  );
}

#[test]
fn redshift__revoke__datashare__account__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE USAGE ON DATASHARE ds FROM ACCOUNT '123456789'",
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
    (Identifier "ds"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "ACCOUNT")
      (Whitespace " ")
      (String "'123456789'"))))"#
  );
}

#[test]
fn redshift__revoke__datashare__via_catalog__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REVOKE USAGE ON DATASHARE myds FROM ACCOUNT '987654321' VIA DATA CATALOG",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "VIA")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (Identifier "CATALOG"))"#
  );
}
