use super::*;

/// Spark CREATE TABLE ... USING parquet PARTITIONED BY (col)
#[test]
fn spark__create_table__partitioned_by__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (id INT) USING parquet PARTITIONED BY (id)",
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
  (RParen ")")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "parquet"))
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionedBy "PARTITIONED BY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "id")
      (DataType))
    (RParen ")")))"#
  );
}

/// Spark CREATE TABLE ... USING delta
#[test]
fn spark__create_table__using_delta__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (id INT) USING delta",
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
  (RParen ")")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "delta")))"#
  );
}

/// Spark CREATE TABLE ... LOCATION 'path'
#[test]
fn spark__create_table__location__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (id INT) LOCATION '/path'",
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
  (RParen ")")
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/path'"))))"#
  );
}
