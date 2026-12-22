use super::*;

/// Trino INTERVAL YEAR TO MONTH: interval type with qualifier inside DataType node
#[test]
fn trino__create_table__interval_year_to_month__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (a INTERVAL YEAR TO MONTH)",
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
      (KeywordInterval "INTERVAL")
      (Whitespace " ")
      (KeywordYear "YEAR")
      (Whitespace " ")
      (KeywordTo "TO")
      (Whitespace " ")
      (KeywordMonth "MONTH")))
  (RParen ")"))"#
  );
}

/// Trino INTERVAL DAY TO SECOND: interval type with qualifier inside DataType node
#[test]
fn trino__create_table__interval_day_to_second__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (a INTERVAL DAY TO SECOND)",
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
      (KeywordInterval "INTERVAL")
      (Whitespace " ")
      (KeywordDay "DAY")
      (Whitespace " ")
      (KeywordTo "TO")
      (Whitespace " ")
      (KeywordSecond "SECOND")))
  (RParen ")"))"#
  );
}

/// Trino basic scalar types (TINYINT, SMALLINT, BIGINT, REAL, DOUBLE, BOOLEAN, DATE, TIMESTAMP, DECIMAL)
#[test]
fn trino__create_table__basic_data_types__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (a TINYINT, b SMALLINT, c BIGINT, d REAL, e DOUBLE, f BOOLEAN, g DATE, h TIMESTAMP, i DECIMAL(10,2))",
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
      (KeywordBigint "BIGINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordReal "REAL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "g")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "h")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "i")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "DECIMAL")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Number "2"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Trino ARRAY(T) and MAP(K, V) parameterized types
#[test]
fn trino__create_table__array_map_types__should_parse() {
  // ARRAY(T)
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (col ARRAY(INTEGER))",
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
      (KeywordArray "ARRAY")
      (DataTypeParameter
        (LParen "(")
        (KeywordInteger "INTEGER")
        (RParen ")"))))
  (RParen ")"))"#
  );
  // MAP(K, V)
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (col MAP(VARCHAR, INTEGER))",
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
      (KeywordMap "MAP")
      (DataTypeParameter
        (LParen "(")
        (KeywordVarchar "VARCHAR")
        (Comma ",")
        (Whitespace " ")
        (KeywordInteger "INTEGER")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Trino QDIGEST(T) and TDIGEST types
#[test]
fn trino__create_table__qdigest_tdigest_types__should_parse() {
  // QDIGEST(T)
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (col QDIGEST(DOUBLE))",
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
      (KeywordQdigest "QDIGEST")
      (DataTypeParameter
        (LParen "(")
        (KeywordDouble "DOUBLE")
        (RParen ")"))))
  (RParen ")"))"#
  );
  // TDIGEST
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (col TDIGEST)",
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
      (KeywordTdigest "TDIGEST")))
  (RParen ")"))"#
  );
}

/// Trino JSON and UUID types
#[test]
fn trino__create_table__json_uuid_types__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (a JSON, b UUID)",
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
      (KeywordJson "JSON")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordUuid "UUID")))
  (RParen ")"))"#
  );
}

/// Trino IPADDRESS, HYPERLOGLOG, P4HYPERLOGLOG, GEOMETRY, SPHERICALGEOGRAPHY types
#[test]
fn trino__create_table__special_types__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (a IPADDRESS, b HYPERLOGLOG, c P4HYPERLOGLOG, d GEOMETRY, e SPHERICALGEOGRAPHY)",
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
      (KeywordIpaddress "IPADDRESS")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordHyperloglog "HYPERLOGLOG")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordP4hyperloglog "P4HYPERLOGLOG")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordGeometry "GEOMETRY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordSphericalgeography "SPHERICALGEOGRAPHY")))
  (RParen ")"))"#
  );
}

/// Trino NUMBER arbitrary precision type
#[test]
fn trino__data_type__number__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (col NUMBER)",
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
      (KeywordNumber "NUMBER")))
  (RParen ")"))"#
  );
}

/// Trino VARIANT semi-structured type
#[test]
fn trino__data_type__variant__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (col VARIANT)",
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
      (KeywordVariant "VARIANT")))
  (RParen ")"))"#
  );
}

/// Trino ROW(field T, ...) named struct type as a column type in CREATE TABLE
#[test]
fn trino__create_table__row_column_type__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (info ROW(name VARCHAR, age INT))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "info")
    (DataType
      (Whitespace " ")
      (KeywordRow "ROW")
      (DataTypeParameter
        (LParen "(")
        (ColumnDefinition
          (Identifier "name")
          (DataType
            (Whitespace " ")
            (KeywordVarchar "VARCHAR")))
        (Comma ",")
        (ColumnDefinition
          (Whitespace " ")
          (Identifier "age")
          (DataType
            (Whitespace " ")
            (KeywordInt "INT")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
