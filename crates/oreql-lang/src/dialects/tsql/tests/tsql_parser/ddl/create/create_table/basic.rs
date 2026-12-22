use super::*;

#[test]
fn tsql__create_table__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE users (id INT PRIMARY KEY, name NVARCHAR(100) NOT NULL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__create_table__temp_and_global_temp__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE #local_tmp (id INT); CREATE TABLE ##global_tmp (id INT)",
    r##"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "#local_tmp")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"##
  );
}

#[test]
fn tsql__create_table__on_filegroup__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE dbo.docs (id INT PRIMARY KEY, body NVARCHAR(MAX)) ON [PRIMARY] TEXTIMAGE_ON [PRIMARY]",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "docs"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "body")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (Identifier "MAX")
        (RParen ")"))))
  (RParen ")")
  (FilegroupProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "[PRIMARY]"))
  (FilegroupProperty
    (Whitespace " ")
    (KeywordTextimageOn "TEXTIMAGE_ON")
    (Whitespace " ")
    (Identifier "[PRIMARY]")))"#
  );
}

#[test]
fn tsql__create_table_if_not_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE IF NOT EXISTS t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__create_temp_table__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TEMP TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}
