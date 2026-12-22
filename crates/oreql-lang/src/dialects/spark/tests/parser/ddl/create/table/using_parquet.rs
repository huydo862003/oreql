use super::*;

/// Spark `CREATE TABLE ... USING parquet` with file format
#[test]
fn spark__create_table__using_parquet__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE events (id BIGINT) USING parquet",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "events")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "parquet")))"#
  );
}
