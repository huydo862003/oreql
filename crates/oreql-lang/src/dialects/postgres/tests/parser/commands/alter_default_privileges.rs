use super::*;

#[test]
fn postgres__alter_default_privileges__for_role__revoke__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DEFAULT PRIVILEGES FOR ROLE myrole REVOKE SELECT ON TABLES FROM readonly",
    r#"(AlterDefaultPrivilegesStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (KeywordPrivileges "PRIVILEGES")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "myrole")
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
        (Identifier "readonly")))))"#
  );
}

#[test]
fn postgres__alter_default_privileges__grant_select_on_tables__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT ON TABLES TO readonly",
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
  (KeywordPublic "public")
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
        (Identifier "readonly")))))"#
  );
}

#[test]
fn postgres__alter_default_privileges__schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT ON TABLES TO PUBLIC",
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
  (KeywordPublic "public")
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
        (KeywordPublic "PUBLIC")))))"#
  );
}
