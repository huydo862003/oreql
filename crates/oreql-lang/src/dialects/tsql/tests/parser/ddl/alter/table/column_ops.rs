use super::*;

/// T-SQL ALTER TABLE DROP COLUMN, ALTER COLUMN
#[test]
fn tsql__alter_table__drop_alter_column__should_parse() {
  // DROP COLUMN
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t DROP COLUMN col",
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
    (Identifier "col")))"#
  );
  // ALTER COLUMN
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ALTER COLUMN col NVARCHAR(50) NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")")))
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn tsql__alter_table__add_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ADD col INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}
