use super::*;

/// SQLite type affinity data types
#[test]
fn sqlite__create_table__data_types__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (col1 REAL, col2 NUMERIC, col3 BLOB)",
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
      (KeywordReal "REAL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col2")
    (DataType
      (Whitespace " ")
      (KeywordNumeric "NUMERIC")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col3")
    (DataType
      (Whitespace " ")
      (KeywordBlob "BLOB")))
  (RParen ")"))"#
  );
}

/// SQLite text affinity types: TEXT, CHARACTER, VARCHAR, NCHAR, CLOB
#[test]
fn sqlite__create_table__text_affinity_types__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a TEXT, b CHARACTER(10), c VARCHAR(50), d NCHAR(5), e CLOB)",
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
      (KeywordText "TEXT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordCharacter "CHARACTER")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordNchar "NCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "5"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordClob "CLOB")))
  (RParen ")"))"#
  );
}
