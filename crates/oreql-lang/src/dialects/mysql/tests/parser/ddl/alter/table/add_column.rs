use super::*;

/// MySQL ALTER IGNORE TABLE t ... suppresses duplicate key errors
#[test]
fn mysql__alter_ignore_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER IGNORE TABLE t ADD COLUMN col INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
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
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

/// MySQL ALTER TABLE ... ADD COLUMN
#[test]
fn mysql__alter_table__add_column__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD COLUMN col INT",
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
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

/// MySQL ALTER TABLE ... ADD COLUMN (col1 type, col2 type): multi-column ADD COLUMN
#[test]
fn mysql__alter_table__add_multiple_columns__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD COLUMN (col1 INT, col2 VARCHAR(100))",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterAddMultipleColumnsClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "col1")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "col2")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (RParen ")"))))
    (RParen ")")))"#
  );
}
