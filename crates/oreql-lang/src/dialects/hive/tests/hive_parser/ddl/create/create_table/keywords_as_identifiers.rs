use super::*;

#[test]
fn hive__create_table__location_as_column_name__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (location STRING, format INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordLocation "location")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordFormat "format")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__show_as_table_name__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE show (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (KeywordShow "show")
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
fn hive__create_table__overwrite_as_column__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (overwrite INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordOverwrite "overwrite")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}
