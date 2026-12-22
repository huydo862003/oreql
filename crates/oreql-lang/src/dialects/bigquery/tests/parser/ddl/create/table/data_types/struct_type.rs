use super::*;

/// BigQuery STRUCT<field type, ...> column type
#[test]
fn bigquery__create_table__struct_col__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a STRUCT<x INT64, y STRING>)",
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
      (KeywordStruct "STRUCT")
      (Lt "<")
      (ColumnDefinition
        (Identifier "x")
        (DataType
          (Whitespace " ")
          (KeywordInt64 "INT64")))
      (Comma ",")
      (ColumnDefinition
        (Whitespace " ")
        (Identifier "y")
        (DataType
          (Whitespace " ")
          (KeywordString "STRING")))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// BigQuery `OBJECT(key value_type)` typed object column
#[test]
fn bigquery__create_table__object_type__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (col OBJECT(name STRING, age INT64))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordObject "OBJECT")
      (DataTypeParameter
        (LParen "(")
        (ColumnDefinition
          (Identifier "name")
          (DataType
            (Whitespace " ")
            (KeywordString "STRING")))
        (Comma ",")
        (ColumnDefinition
          (Whitespace " ")
          (Identifier "age")
          (DataType
            (Whitespace " ")
            (KeywordInt64 "INT64")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
