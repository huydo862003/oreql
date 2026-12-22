use super::*;

/// ALTER DOMAIN: rename (SQL standard DDL)
#[test]
fn base__alter_domain__rename__should_parse() {
  assert_tree!(
    "ALTER DOMAIN my_type RENAME TO new_type",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "my_type")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_type")))"#
  );
}

/// ALTER DOMAIN: change owning schema
#[test]
fn base__alter_domain__set_schema__should_parse() {
  assert_tree!(
    "ALTER DOMAIN my_type SET SCHEMA public",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "my_type")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "public")))"#
  );
}
