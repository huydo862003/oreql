use super::*;

/// T-SQL dialect-specific data types
#[test]
fn tsql__create_table__data_types__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col1 BIT, col2 MONEY, col3 UNIQUEIDENTIFIER, col4 DATETIME2, col5 VARBINARY(MAX))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col1")
    (DataType
      (Whitespace " ")
      (KeywordBit "BIT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col2")
    (DataType
      (Whitespace " ")
      (KeywordMoney "MONEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col3")
    (DataType
      (Whitespace " ")
      (KeywordUniqueidentifier "UNIQUEIDENTIFIER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col4")
    (DataType
      (Whitespace " ")
      (KeywordDatetime2 "DATETIME2")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col5")
    (DataType
      (Whitespace " ")
      (KeywordVarbinary "VARBINARY")
      (DataTypeParameter
        (LParen "(")
        (Identifier "MAX")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// T-SQL deprecated LOB types: image, text, ntext - rowversion - sysname (Identifier)
#[test]
fn tsql__create_table__legacy_types__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (a image, b text, c ntext, d rowversion, e sysname)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordImage "image")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordText "text")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordNtext "ntext")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordRowversion "rowversion")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (Identifier "sysname")))
  (RParen ")"))"#
  );
}
