use super::*;

#[test]
fn hive__create_table__array_type__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (tags ARRAY<STRING>)"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "tags")
    (DataType
      (Whitespace " ")
      (KeywordArray "ARRAY")
      (Lt "<")
      (DataType
        (KeywordString "STRING"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__map_type__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (props MAP<STRING, INT>)"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "props")
    (DataType
      (Whitespace " ")
      (KeywordMap "MAP")
      (Lt "<")
      (DataType
        (KeywordString "STRING"))
      (Comma ",")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__struct_type__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (addr STRUCT<city:STRING, zip:INT>)"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "addr")
    (DataType
      (Whitespace " ")
      (KeywordStruct "STRUCT")
      (Lt "<")
      (ColumnDefinition
        (Identifier "city")
        (Colon ":")
        (DataType
          (KeywordString "STRING")))
      (Comma ",")
      (ColumnDefinition
        (Whitespace " ")
        (Identifier "zip")
        (Colon ":")
        (DataType
          (KeywordInt "INT")))
      (Gt ">")))
  (RParen ")"))"#
  );
}
