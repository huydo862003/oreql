use super::*;

/// PARTITIONED BY (cols): high consensus across Hive, Spark, BigQuery, Databricks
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

#[test]
fn base__create_table__partitioned_by_other__should_parse() {
  assert_tree!(
    "CREATE TABLE sales (id INT, dt DATE) PARTITIONED BY (dt)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "sales")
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
    (Identifier "dt")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionedBy "PARTITIONED BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "dt")
      (RParen ")"))))"#
  );
}

#[test]
fn base__create_table__partitioned_by_multi__should_parse() {
  assert_tree!(
    "CREATE TABLE logs (id INT, year INT, month INT) PARTITIONED BY (year, month)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "logs")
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
    (Identifier "year")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "month")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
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
