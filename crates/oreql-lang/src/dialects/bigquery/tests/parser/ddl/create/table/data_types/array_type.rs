use super::*;

/// BigQuery ARRAY<T> column type with parameterized element type
#[test]
fn bigquery__create_table__array_int64_col__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a ARRAY<INT64>)",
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
      (KeywordArray "ARRAY")
      (Lt "<")
      (DataType
        (KeywordInt64 "INT64"))
      (Gt ">")))
  (RParen ")"))"#
  );
}
