use super::*;

/// Databricks CREATE TABLE ... USING delta TBLPROPERTIES (...)
#[test]
fn databricks__ddl__create_table__using_delta_tblproperties__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT) USING delta TBLPROPERTIES ('delta.enableChangeDataFeed' = 'true')",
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
    (KeywordDelta "delta"))
  (TablePropertiesProperty
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'delta.enableChangeDataFeed'"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'true'")))
      (RParen ")"))))"#
  );
}

/// Databricks CREATE TABLE t PARTITIONED BY (dt DATE) LOCATION '/path'
#[test]
fn databricks__ddl__create_table__partitioned_by_typed_col_with_location__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t PARTITIONED BY (dt DATE) LOCATION '/path'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
    (RParen ")"))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/path'"))))"#
  );
}

/// Databricks DECFLOAT(p) base-10 floating-point type
#[test]
fn databricks__create_table__decfloat__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (col DECFLOAT(10))",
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
      (KeywordDecfloat "DECFLOAT")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Databricks GEOGRAPHY/GEOMETRY spatial types
#[test]
fn databricks__create_table__geography_types__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (a GEOGRAPHY, b GEOMETRY)",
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
      (KeywordGeography "GEOGRAPHY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordGeometry "GEOMETRY")))
  (RParen ")"))"#
  );
}

/// Databricks FILE / BLOB Unity Catalog reference types
#[test]
fn databricks__create_table__file_blob_types__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (a FILE, b BLOB)",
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
      (KeywordFile "FILE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordBlob "BLOB")))
  (RParen ")"))"#
  );
}

/// Databricks TIME time-of-day type: parses as KeywordTime
#[test]
fn databricks__create_table__time_type__should_parse() {
  assert_tree!(
    DatabricksDialect,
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
