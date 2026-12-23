use super::*;

#[test]
fn redshift__alter_default_privileges__grant__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DEFAULT PRIVILEGES GRANT SELECT ON TABLES TO user1",
    r#"(AlterDefaultPrivilegesStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (KeywordPrivileges "PRIVILEGES")
  (GrantStatement
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (PrivilegeList
      (Privilege
        (Whitespace " ")
        (KeywordSelect "SELECT")))
    (GrantTargetClause
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (KeywordTables "TABLES"))
    (Whitespace " ")
    (KeywordTo "TO")
    (GranteeList
      (Grantee
        (Whitespace " ")
        (Identifier "user1")))))"#
  );
}

#[test]
fn redshift__alter_default_privileges__revoke__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DEFAULT PRIVILEGES REVOKE SELECT ON TABLES FROM user1",
    r#"(AlterDefaultPrivilegesStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (KeywordPrivileges "PRIVILEGES")
  (RevokeStatement
    (Whitespace " ")
    (KeywordRevoke "REVOKE")
    (PrivilegeList
      (Privilege
        (Whitespace " ")
        (KeywordSelect "SELECT")))
    (GrantTargetClause
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (KeywordTables "TABLES"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (GranteeList
      (Grantee
        (Whitespace " ")
        (Identifier "user1")))))"#
  );
}

#[test]
fn redshift__alter_default_privileges__in_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DEFAULT PRIVILEGES IN SCHEMA myschema GRANT SELECT ON TABLES TO user1",
    r#"(AlterDefaultPrivilegesStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (KeywordPrivileges "PRIVILEGES")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (GrantStatement
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (PrivilegeList
      (Privilege
        (Whitespace " ")
        (KeywordSelect "SELECT")))
    (GrantTargetClause
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (KeywordTables "TABLES"))
    (Whitespace " ")
    (KeywordTo "TO")
    (GranteeList
      (Grantee
        (Whitespace " ")
        (Identifier "user1")))))"#
  );
}

#[test]
fn redshift__alter_default_privileges__for_user__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DEFAULT PRIVILEGES FOR USER alice GRANT SELECT ON TABLES TO user1",
    r#"(AlterDefaultPrivilegesStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (KeywordPrivileges "PRIVILEGES")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (GrantStatement
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (PrivilegeList
      (Privilege
        (Whitespace " ")
        (KeywordSelect "SELECT")))
    (GrantTargetClause
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (KeywordTables "TABLES"))
    (Whitespace " ")
    (KeywordTo "TO")
    (GranteeList
      (Grantee
        (Whitespace " ")
        (Identifier "user1")))))"#
  );
}
