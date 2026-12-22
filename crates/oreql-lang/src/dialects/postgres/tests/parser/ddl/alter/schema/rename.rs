use super::*;

#[test]
fn postgres__alter_schema__rename__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SCHEMA \"old_schema\" RENAME TO \"new_schema\"",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "\"old_schema\"")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_schema\"")))"#
  );
}

#[test]
fn postgres__alter_schema__rename__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SCHEMA IF EXISTS old_schema RENAME TO new_schema",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "old_schema")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_schema")))"#
  );
}
