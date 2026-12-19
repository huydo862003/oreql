use super::*;

/// CREATE TABLE with SERIAL auto-increment column
#[test]
fn postgres__create_table__serial_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id SERIAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordSerial "SERIAL")))
  (RParen ")"))"#
  );
}

/// CREATE TABLE with BIGSERIAL column
#[test]
fn postgres__create_table__bigserial_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id BIGSERIAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigserial "BIGSERIAL")))
  (RParen ")"))"#
  );
}

/// CREATE TABLE with SMALLSERIAL column
#[test]
fn postgres__create_table__smallserial_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id SMALLSERIAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordSmallserial "SMALLSERIAL")))
  (RParen ")"))"#
  );
}
