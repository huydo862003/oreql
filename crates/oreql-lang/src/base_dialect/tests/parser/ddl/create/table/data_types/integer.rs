use super::*;

#[test]
fn base__create_table__integer_column__should_parse() {
  assert_tree!(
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

/// SMALLINT column type - ISO SQL E011-01
#[test]
fn base__create_table__smallint_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (n SMALLINT)",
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
      (KeywordSmallint "SMALLINT")))
  (RParen ")"))"#
  );
}

/// BIGINT column type - ISO SQL T-172
#[test]
fn base__create_table__bigint_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (n BIGINT)",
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
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table__int_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (n INT)",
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
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// TINYINT column type - 1-byte integer used in MySQL, SQLite etc
#[test]
fn base__create_table__tinyint_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (n TINYINT)",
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
      (KeywordTinyint "TINYINT")))
  (RParen ")"))"#
  );
}
