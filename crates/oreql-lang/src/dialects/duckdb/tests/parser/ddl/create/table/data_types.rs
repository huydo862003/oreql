use super::*;

/// DuckDB integer/float type aliases: FLOAT4, FLOAT8, INT1, INT2, INT4, INT8, SIGNED
#[test]
fn duckdb__create_table__type_aliases__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a FLOAT4, b FLOAT8, c INT1, d INT2, e INT4, f INT8, g SIGNED)",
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
      (Identifier "FLOAT4")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (Identifier "FLOAT8")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (Identifier "INT1")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (Identifier "INT2")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (Identifier "INT4")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (Identifier "INT8")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "g")
    (DataType
      (Whitespace " ")
      (Identifier "SIGNED")))
  (RParen ")"))"#
  );
}

/// DuckDB additional data types: BIGINT, DOUBLE, BLOB, UUID, INTERVAL, BOOLEAN
#[test]
fn duckdb__create_table__data_types__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a BIGINT, b DOUBLE, c BLOB, d UUID, e INTERVAL)",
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
      (KeywordBigint "BIGINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordBlob "BLOB")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordUuid "UUID")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordInterval "INTERVAL")))
  (RParen ")"))"#
  );
}

/// DuckDB extended data types: UHUGEINT, TIMETZ, TIMESTAMP_MS, BIT, TIMESTAMPTZ
#[test]
fn duckdb__create_table__extended_types__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a UHUGEINT, b TIMETZ, c TIMESTAMP_MS, d BIT, e TIMESTAMPTZ)",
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
      (KeywordUhugeint "UHUGEINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (Identifier "TIMETZ")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordTimestampMs "TIMESTAMP_MS")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordBit "BIT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (Identifier "TIMESTAMPTZ")))
  (RParen ")"))"#
  );
}

/// DuckDB HUGEINT - 128-bit signed integer type unique to DuckDB
#[test]
fn duckdb__create_table__hugeint_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a HUGEINT)",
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
      (KeywordHugeint "HUGEINT")))
  (RParen ")"))"#
  );
}

/// DuckDB MAP(K, V) - key-value map type with parameterized key and value types
#[test]
fn duckdb__create_table__map_type_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a MAP(VARCHAR, INT))",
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
      (KeywordMap "MAP")
      (DataTypeParameter
        (LParen "(")
        (KeywordVarchar "VARCHAR")
        (Comma ",")
        (Whitespace " ")
        (KeywordInt "INT")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// DuckDB T[] list declaration syntax and VARINT variable-length integer
#[test]
fn duckdb__create_table__list_type_and_varint__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a INT[], c VARINT)",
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
      (KeywordInt "INT")
      (LBracket "[")
      (RBracket "]")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (Identifier "VARINT")))
  (RParen ")"))"#
  );
}

/// DuckDB ENUM('val1', 'val2') as inline column data type
#[test]
fn duckdb__create_table__inline_enum_type__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (status ENUM('active', 'inactive'))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "status")
    (DataType
      (Whitespace " ")
      (KeywordEnum "ENUM")
      (DataTypeParameter
        (LParen "(")
        (StringLiteral
          (String "'active'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'inactive'"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// DuckDB JSON type as column data type
#[test]
fn duckdb__create_table__json_type__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (payload JSON)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "payload")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON")))
  (RParen ")"))"#
  );
}

/// DuckDB TUPLE(type1, type2) positional unnamed tuple type (Identifier with DataTypeParameter)
#[test]
fn duckdb__create_table__tuple_type__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (col TUPLE(INTEGER, VARCHAR))",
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
      (Identifier "TUPLE")
      (DataTypeParameter
        (LParen "(")
        (KeywordInteger "INTEGER")
        (Comma ",")
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// DuckDB VARIANT universal container type (1.3+)
#[test]
fn duckdb__create_table__col_variant__should_parse() {
  assert_tree!(
    DuckdbDialect,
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
