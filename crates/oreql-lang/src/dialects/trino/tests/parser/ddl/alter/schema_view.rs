use super::*;

/// Trino ALTER SCHEMA RENAME TO new_name
#[test]
fn trino__alter_schema__rename_to__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ALTER SCHEMA s RENAME TO s2",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "s2")))"#
  );
}

/// Trino ALTER SCHEMA SET AUTHORIZATION USER|ROLE name
#[test]
fn trino__alter_schema__set_authorization__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ALTER SCHEMA s SET AUTHORIZATION USER u",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s")
  (AlterSetAuthorizationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordAuthorization "AUTHORIZATION")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (Identifier "u")))"#
  );
}

/// Trino ALTER VIEW SET AUTHORIZATION USER|ROLE name
#[test]
fn trino__alter_view__set_authorization__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ALTER VIEW v SET AUTHORIZATION USER u",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterSetAuthorizationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordAuthorization "AUTHORIZATION")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (Identifier "u")))"#
  );
}

/// Trino ALTER VIEW RENAME TO new_name
#[test]
fn trino__alter_view__rename_to__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ALTER VIEW v RENAME TO v2",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "v2")))"#
  );
}
