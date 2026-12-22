use super::*;

/// Databricks ALTER TABLE column operations
#[test]
fn databricks__alter_table__column_ops__should_parse() {
  // ADD COLUMN
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ADD COLUMN c STRING",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING")))))"#
  );
  // DROP COLUMN
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t DROP COLUMN c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")))"#
  );
  // RENAME COLUMN
  assert_tree!(
    DatabricksDialect,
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

/// Databricks ALTER TABLE t CLUSTER BY (col): liquid clustering
#[test]
fn databricks__alter_table__cluster_by_multi_column__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t CLUSTER BY (region, dt)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableClusterByClause
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "region")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dt")
      (RParen ")"))))"#
  );
}
