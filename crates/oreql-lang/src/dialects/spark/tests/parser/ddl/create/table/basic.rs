use super::*;

#[test]
fn spark__ddl__create_table__basic__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE events (id BIGINT, name STRING)",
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING")))
  (RParen ")"))"#
  );
}

/// Spark TIME type (parsed as KeywordTime)
#[test]
fn spark__create_table__time_type__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (col TIME)",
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
      (KeywordTime "TIME")))
  (RParen ")"))"#
  );
}

/// Spark TIMESTAMP_NTZ_NANOS type with precision parameter
#[test]
fn spark__create_table__timestamp_ntz_nanos_type__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (col TIMESTAMP_NTZ_NANOS(9))",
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
      (KeywordTimestampNtzNanos "TIMESTAMP_NTZ_NANOS")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "9"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Spark CREATE TABLE ... USING parquet PARTITIONED BY (dt DATE)
#[test]
fn spark__ddl__create_table__using_parquet_partitioned_by_typed_col__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (id INT) USING parquet PARTITIONED BY (dt DATE)",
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
      (Identifier "dt")
      (DataType
        (Whitespace " ")
        (KeywordDate "DATE")))
    (RParen ")")))"#
  );
}

/// Spark CREATE TABLE t LIKE source_t: copies schema from another table
#[test]
fn spark__ddl__create_table__like__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t LIKE source_t",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "source_t")))"#
  );
}

/// Spark TIMESTAMP_LTZ and TIMESTAMP_NTZ explicit zone variants
#[test]
fn spark__create_table__timestamp_ltz_ntz__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (a TIMESTAMP_LTZ, b TIMESTAMP_NTZ)",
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
      (KeywordTimestampLtz "TIMESTAMP_LTZ")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordTimestampNtz "TIMESTAMP_NTZ")))
  (RParen ")"))"#
  );
}

/// Spark GEOMETRY/GEOGRAPHY spatial types
#[test]
fn spark__create_table__geometry_types__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (a GEOMETRY, b GEOGRAPHY)",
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
      (KeywordGeometry "GEOMETRY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordGeography "GEOGRAPHY")))
  (RParen ")"))"#
  );
}
