use super::*;

/// Databricks basic CREATE TABLE
#[test]
fn databricks__ddl__create_table__basic__should_parse() {
  assert_tree!(
    DatabricksDialect,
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

/// Databricks CREATE TABLE COMMENT: add human-readable description to the table
#[test]
fn databricks__create_table__comment__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT) COMMENT 'my table'",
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
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'"))))"#
  );
}

/// Databricks CREATE TABLE PARTITIONED BY: define partition columns for data organization
#[test]
fn databricks__create_table__partitioned_by__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT, dt DATE) PARTITIONED BY (dt)",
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

/// Databricks CREATE TABLE TBLPROPERTIES: set Delta/Spark table properties as key-value pairs
#[test]
fn databricks__create_table__tblproperties__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT) TBLPROPERTIES ('delta.enableChangeDataFeed' = 'true')",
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

/// Databricks CREATE TABLE IF NOT EXISTS and PARTITIONED BY
#[test]
fn databricks__ddl__create_table__if_not_exists_partitioned__should_parse() {
  // IF NOT EXISTS
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE IF NOT EXISTS t (id BIGINT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}

/// Databricks dialect-specific data types
#[test]
fn databricks__create_table__data_types__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (a TINYINT, b SMALLINT, c DOUBLE, d BINARY, e BOOLEAN, f TIMESTAMP_NTZ)",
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
      (KeywordTinyint "TINYINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordSmallint "SMALLINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordBinary "BINARY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (Identifier "TIMESTAMP_NTZ")))
  (RParen ")"))"#
  );
}
/// Spark/Databricks extended data types: BYTE, SHORT, LONG, STRING
#[test]
fn databricks__create_table__spark_extended_types__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (a BYTE, b SHORT, c LONG, e STRING)",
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
      (KeywordByte "BYTE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordShort "SHORT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordLong "LONG")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING")))
  (RParen ")"))"#
  );
}

/// Databricks CREATE TABLE column GENERATED ALWAYS AS (expr)
#[test]
fn databricks__create_table__column_generated_always_as__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT, v INT GENERATED ALWAYS AS (id * 2))",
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
    (Identifier "v")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "id")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Databricks CREATE TABLE column COLLATE
#[test]
fn databricks__create_table__column_collate__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (name STRING COLLATE 'en_US')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING"))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (StringLiteral
        (Whitespace " ")
        (String "'en_US'"))))
  (RParen ")"))"#
  );
}

/// Databricks CREATE TABLE PRIMARY KEY constraint
#[test]
fn databricks__create_table__primary_key__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT, PRIMARY KEY (id))",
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
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Databricks CREATE TABLE FOREIGN KEY constraint
#[test]
fn databricks__create_table__foreign_key__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT, FOREIGN KEY (id) REFERENCES other (id))",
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
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "other")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Databricks CREATE TABLE column MASK clause (Unity Catalog data masking)
#[test]
fn databricks__create_table__column_mask__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT, name STRING MASK mask_func)",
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
      (KeywordString "STRING"))
    (MaskConstraint
      (Whitespace " ")
      (KeywordMask "MASK")
      (Whitespace " ")
      (Identifier "mask_func")))
  (RParen ")"))"#
  );
}

/// Databricks CREATE TABLE WITH ROW FILTER clause
#[test]
fn databricks__create_table__with_row_filter__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id INT) WITH ROW FILTER row_filter_func ON (id)",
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
  (RowFilterProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordFilter "FILTER")
    (Whitespace " ")
    (Identifier "row_filter_func")
    (Whitespace " ")
    (KeywordOn "ON")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
}

/// Databricks/Spark complex types: ARRAY<T>, MAP<K,V>, STRUCT<field:T>
#[test]
fn databricks__create_table__complex_types__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (a ARRAY<INT>, b MAP<STRING, INT>, c STRUCT<x: INT, y: STRING>)",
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
        (KeywordInt "INT"))
      (Gt ">")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordStruct "STRUCT")
      (Lt "<")
      (ColumnDefinition
        (Identifier "x")
        (Colon ":")
        (DataType
          (Whitespace " ")
          (KeywordInt "INT")))
      (Comma ",")
      (ColumnDefinition
        (Whitespace " ")
        (Identifier "y")
        (Colon ":")
        (DataType
          (Whitespace " ")
          (KeywordString "STRING")))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// Databricks INTERVAL type as column data type
#[test]
fn databricks__create_table__interval_type__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (dur INTERVAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "dur")
    (DataType
      (Whitespace " ")
      (KeywordInterval "INTERVAL")))
  (RParen ")"))"#
  );
}

/// Databricks VARIANT and OBJECT semi-structured types
#[test]
fn databricks__create_table__variant_object_types__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (a VARIANT, b OBJECT)",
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
      (KeywordVariant "VARIANT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordObject "OBJECT")))
  (RParen ")"))"#
  );
}

/// Databricks VOID type
#[test]
fn databricks__create_table__void_type__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (a VOID)",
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
      (KeywordVoid "VOID")))
  (RParen ")"))"#
  );
}
