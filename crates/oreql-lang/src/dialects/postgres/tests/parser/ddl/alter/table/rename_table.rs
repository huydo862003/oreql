use super::*;

/// ALTER TABLE RENAME TO
#[test]
fn postgres__alter_table__rename_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RENAME TO new_name",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
}

#[test]
fn postgres__alter_table__rename_table__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE \"old_t\" RENAME TO \"new_t\"",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "\"old_t\"")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_t\"")))"#
  );
}

#[test]
fn postgres__alter_table__rename_table__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE IF EXISTS myschema.old_t RENAME TO new_t",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "old_t"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_t")))"#
  );
}
