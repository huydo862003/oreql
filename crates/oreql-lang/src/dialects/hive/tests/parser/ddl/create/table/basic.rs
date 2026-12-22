use super::*;

#[test]
fn hive__ddl__create_table__basic__should_parse() {
  assert_tree!(
    HiveDialect,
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

/// Hive dialect-specific data types
#[test]
fn hive__create_table__data_types__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (col1 TINYINT, col2 FLOAT, col3 BINARY, col4 BOOLEAN)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col1")
    (DataType
      (Whitespace " ")
      (KeywordTinyint "TINYINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col2")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col3")
    (DataType
      (Whitespace " ")
      (KeywordBinary "BINARY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col4")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (RParen ")"))"#
  );
}

/// Hive NUMERIC(p,s) and DOUBLE PRECISION types
#[test]
fn hive__create_table__numeric_double_precision__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (a NUMERIC(10,2), b DOUBLE PRECISION)",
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
      (KeywordNumeric "NUMERIC")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Number "2"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordDoublePrecision "DOUBLE PRECISION")))
  (RParen ")"))"#
  );
}

/// Hive bare-unit interval literals (INTERVAL 'n' DAY/MONTH/YEAR/HOUR/MINUTE/SECOND)
#[test]
fn hive__select__interval_bare_unit__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT INTERVAL '5' DAY",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (IntervalLiteral
        (Whitespace " ")
        (KeywordInterval "INTERVAL")
        (StringLiteral
          (Whitespace " ")
          (String "'5'"))
        (Whitespace " ")
        (Identifier "DAY")))))"#
  );
}

/// Hive UNIONTYPE<type1, type2, ...> tagged union complex type
#[test]
fn hive__create_table__uniontype__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (a UNIONTYPE<INT, STRING>)",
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
      (KeywordUniontype "UNIONTYPE")
      (Lt "<")
      (DataType
        (KeywordInt "INT"))
      (Comma ",")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// Hive create_union(tag, val1, val2, ...) UNIONTYPE constructor
#[test]
fn hive__select__create_union__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT create_union(0, 42, 'hello')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "create_union")
        (LParen "(")
        (NumberLiteral
          (Number "0"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "42"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'hello'"))
        (RParen ")")))))"#
  );
}

/// Hive CREATE EXTERNAL TABLE t LOCATION '...'
#[test]
fn hive__create_table__external__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE EXTERNAL TABLE t (id BIGINT) LOCATION '/data/t'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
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
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'"))))"#
  );
}

/// Hive CREATE TABLE t CLUSTERED BY (col) INTO n BUCKETS
#[test]
fn hive__create_table__clustered_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id BIGINT) CLUSTERED BY (id) INTO 8 BUCKETS",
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
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (ClusteredByProperty
    (Whitespace " ")
    (KeywordClusteredBy "CLUSTERED BY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (Whitespace " ")
    (KeywordInto "INTO")
    (NumberLiteral
      (Whitespace " ")
      (Number "8"))
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")))"#
  );
}

/// Hive CREATE TABLE t CLUSTERED BY (col) SORTED BY (col) INTO n BUCKETS
#[test]
fn hive__create_table__clustered_by_sorted__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id BIGINT, dt STRING) CLUSTERED BY (id) SORTED BY (dt ASC) INTO 8 BUCKETS",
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
      (KeywordBigint "BIGINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "dt")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING")))
  (RParen ")")
  (ClusteredByProperty
    (Whitespace " ")
    (KeywordClusteredBy "CLUSTERED BY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (Whitespace " ")
    (KeywordSortedBy "SORTED BY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "dt")
      (Whitespace " ")
      (KeywordAsc "ASC"))
    (RParen ")")
    (Whitespace " ")
    (KeywordInto "INTO")
    (NumberLiteral
      (Whitespace " ")
      (Number "8"))
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")))"#
  );
}

/// Hive CREATE TABLE t SKEWED BY (cols) ON (vals)
#[test]
fn hive__create_table__skewed_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (a INT, b INT) SKEWED BY (a) ON (1, 2, 3)",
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
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (SkewedByProperty
    (Whitespace " ")
    (KeywordSkewed "SKEWED")
    (Whitespace " ")
    (KeywordBy "BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (RParen ")"))
    (Whitespace " ")
    (KeywordOn "ON")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "3"))
      (RParen ")"))))"#
  );
}

/// Hive CREATE TABLE with ARRAY<T> complex column type
#[test]
fn hive__create_table__array_type__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (tags ARRAY<STRING>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "tags")
    (DataType
      (Whitespace " ")
      (KeywordArray "ARRAY")
      (Lt "<")
      (DataType
        (KeywordString "STRING"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// Hive CREATE TABLE with MAP<K,V> complex column type
#[test]
fn hive__create_table__map_type__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (props MAP<STRING, INT>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "props")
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
  (RParen ")"))"#
  );
}

/// Hive CREATE TABLE with STRUCT<field:type> complex column type
#[test]
fn hive__create_table__struct_type__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (addr STRUCT<city:STRING, zip:INT>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "addr")
    (DataType
      (Whitespace " ")
      (KeywordStruct "STRUCT")
      (Lt "<")
      (ColumnDefinition
        (Identifier "city")
        (Colon ":")
        (DataType
          (KeywordString "STRING")))
      (Comma ",")
      (ColumnDefinition
        (Whitespace " ")
        (Identifier "zip")
        (Colon ":")
        (DataType
          (KeywordInt "INT")))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// Hive INTERVAL as column data type
#[test]
fn hive__create_table__interval_type__should_parse() {
  assert_tree!(
    HiveDialect,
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
