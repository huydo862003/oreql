use super::*;

#[test]
fn base__create_table__date_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (d DATE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")"))"#
  );
}

/// TIME column type - ISO SQL F051-02
#[test]
fn base__create_table__time_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (t TIME)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "t")
    (DataType
      (Whitespace " ")
      (KeywordTime "TIME")))
  (RParen ")"))"#
  );
}

/// JSON column data type - SQL:2023 native JSON type
#[test]
fn base__create_table__timestamp_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (ts TIMESTAMP)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "ts")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")))
  (RParen ")"))"#
  );
}

/// CLOB column type - ISO SQL T049 large object type
#[test]
fn base__create_table__interval_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (d INTERVAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordInterval "INTERVAL")))
  (RParen ")"))"#
  );
}
