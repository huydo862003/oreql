use super::*;

/// PARTITIONED BY (cols) - high consensus across Hive, Spark, BigQuery, Databricks
#[test]
fn base__create_table__partitioned_by__should_parse() {
  assert_tree!(
    "CREATE TABLE t (id INT, name TEXT) PARTITIONED BY (year, month)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionedBy "PARTITIONED BY")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "year")
      (Comma ",")
      (Whitespace " ")
      (Identifier "month")
      (RParen ")"))))"#
  );
}
