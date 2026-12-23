use super::*;

#[test]
fn sqlite__create_table__integer_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (n INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "n")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__create_table__int4_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (n INT4)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "n")
    (DataType
      (Whitespace " ")
      (KeywordInt4 "INT4")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__create_table__int8_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (n INT8)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "n")
    (DataType
      (Whitespace " ")
      (KeywordInt8 "INT8")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__create_table__int32_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (n INT32)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "n")
    (DataType
      (Whitespace " ")
      (KeywordInt32 "INT32")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__create_table__int64_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (n INT64)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "n")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__create_table__byte_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (n BYTE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "n")
    (DataType
      (Whitespace " ")
      (KeywordByte "BYTE")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__create_table__numeric_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (amount NUMERIC(10, 2))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "amount")
    (DataType
      (Whitespace " ")
      (KeywordNumeric "NUMERIC")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
