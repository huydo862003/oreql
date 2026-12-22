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

#[test]
fn redshift__grant__alter_on_datashare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT ALTER ON DATASHARE myshare TO NAMESPACE 'ns123'",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordAlter "ALTER")))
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
      (String "'ns123'"))))"#
  );
}

#[test]
fn redshift__grant__share_on_datashare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT SHARE ON DATASHARE myshare TO NAMESPACE 'ns456'",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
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
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "NAMESPACE")
      (Whitespace " ")
      (String "'ns456'"))))"#
  );
}

#[test]
fn redshift__grant__datashare__multi_namespace__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT USAGE ON DATASHARE ds TO ACCOUNT '123456789'",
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
    (Identifier "ds"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "ACCOUNT")
      (Whitespace " ")
      (String "'123456789'"))))"#
  );
}

#[test]
fn redshift__grant__datashare__account__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT USAGE ON DATASHARE myds TO ACCOUNT '987654321' VIA DATA CATALOG",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "VIA")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (Identifier "CATALOG"))"#
  );
}
