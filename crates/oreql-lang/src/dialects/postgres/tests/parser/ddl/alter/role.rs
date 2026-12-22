use super::*;

#[test]
fn postgres__alter_role__with_createdb__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER ROLE admin WITH CREATEDB",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "CREATEDB"))"#
  );
}

#[test]
fn postgres__alter_role__rename_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER ROLE admin RENAME TO superadmin",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (AlterRoleRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "superadmin")))"#
  );
}

#[test]
fn postgres__alter_role__superuser__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER ROLE alice WITH SUPERUSER LOGIN",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "SUPERUSER")
  (Whitespace " ")
  (Identifier "LOGIN"))"#
  );
}

#[test]
fn postgres__alter_role__set_config__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER ROLE alice SET search_path TO myschema",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn postgres__alter_role__reset_config__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER ROLE alice RESET search_path",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordReset "RESET")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}
