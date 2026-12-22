use super::*;

/// ALTER TABLE RENAME COLUMN
#[test]
fn postgres__alter_table__rename_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RENAME COLUMN old TO new",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameColumnClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "old")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new")))"#
  );
}

#[test]
fn postgres__alter_table__rename_column__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RENAME COLUMN \"old_col\" TO \"new_col\"",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameColumnClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "\"old_col\"")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_col\"")))"#
  );
}

#[test]
fn postgres__alter_table__rename_column__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE myschema.t RENAME COLUMN a TO b",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
  (AlterTableRenameColumnClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "a")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "b")))"#
  );
}
