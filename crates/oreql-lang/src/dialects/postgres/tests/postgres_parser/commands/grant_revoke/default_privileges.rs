use super::*;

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
  (Identifier "public")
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
