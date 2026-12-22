use super::*;

/// ClickHouse Nullable(T) wraps a type to allow NULL values
#[test]
fn clickhouse__create_table__data_types__nullable__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (col Nullable(UInt64))",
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
      (KeywordNullable "Nullable")
      (DataTypeParameter
        (LParen "(")
        (KeywordUint64 "UInt64")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// ClickHouse Array(T) for array column type
#[test]
fn clickhouse__create_table__data_types__array__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (tags Array(String))",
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
      (KeywordArray "Array")
      (DataTypeParameter
        (LParen "(")
        (KeywordString "String")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// ClickHouse Map(K, V) for map column type
#[test]
fn clickhouse__create_table__data_types__map__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (props Map(String, UInt64))",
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
      (KeywordMap "Map")
      (DataTypeParameter
        (LParen "(")
        (KeywordString "String")
        (Comma ",")
        (Whitespace " ")
        (KeywordUint64 "UInt64")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// ClickHouse basic integer and float data types
#[test]
fn clickhouse__create_table__basic_int_float_types__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (a UInt8, b Int64, c Float32, d Float64)",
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
      (KeywordUint8 "UInt8")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "Int64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordFloat32 "Float32")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordFloat64 "Float64")))
  (RParen ")"))"#
  );
}

/// ClickHouse extended data types: Int128, UInt256, FixedString, Date32, DateTime64, IPv4, Nullable, LowCardinality
#[test]
fn clickhouse__create_table__extended_types__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (a Int128, b UInt256, c FixedString(10), d Date32, e DateTime64(3), f IPv4, g Nullable(Int32), h LowCardinality(String))",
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
      (KeywordInt128 "Int128")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordUint256 "UInt256")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordFixedstring "FixedString")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordDate32 "Date32")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordDatetime64 "DateTime64")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "3"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (KeywordIpv4 "IPv4")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "g")
    (DataType
      (Whitespace " ")
      (KeywordNullable "Nullable")
      (DataTypeParameter
        (LParen "(")
        (KeywordInt32 "Int32")
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "h")
    (DataType
      (Whitespace " ")
      (KeywordLowcardinality "LowCardinality")
      (DataTypeParameter
        (LParen "(")
        (KeywordString "String")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// ClickHouse BFloat16, Decimal32(S), Tuple(T...), Nothing types
#[test]
fn clickhouse__create_table__bfloat16_decimal32_tuple_nothing__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (a BFloat16, b Decimal32(2), c Tuple(Int32, String), e Nothing)",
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
      (KeywordBfloat16 "BFloat16")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordDecimal32 "Decimal32")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "2"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordTuple "Tuple")
      (DataTypeParameter
        (LParen "(")
        (KeywordInt32 "Int32")
        (Comma ",")
        (Whitespace " ")
        (KeywordString "String")
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordNothing "Nothing")))
  (RParen ")"))"#
  );
}

/// ClickHouse Enum8/Enum16 with value assignments and Time/Time64 types
#[test]
fn clickhouse__create_table__enum_and_time__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (a Enum8('v1' = 1, 'v2' = 2), b Time, c Time64(3))",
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
      (KeywordEnum8 "Enum8")
      (DataTypeParameter
        (LParen "(")
        (BinaryExpression
          (StringLiteral
            (String "'v1'"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))
        (Comma ",")
        (BinaryExpression
          (StringLiteral
            (Whitespace " ")
            (String "'v2'"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordTime "Time")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (Identifier "Time64")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "3"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// ClickHouse JSON, Dynamic, Variant, AggregateFunction types
#[test]
fn clickhouse__create_table__json_dynamic_variant_aggregate__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (a JSON, b Dynamic, c Variant(Int32, String), d AggregateFunction(sum, Int64))",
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
      (Identifier "Dynamic")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (Identifier "Variant")
      (DataTypeParameter
        (LParen "(")
        (KeywordInt32 "Int32")
        (Comma ",")
        (Whitespace " ")
        (KeywordString "String")
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (Identifier "AggregateFunction")
      (DataTypeParameter
        (LParen "(")
        (Identifier "sum")
        (Comma ",")
        (Whitespace " ")
        (KeywordInt64 "Int64")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// ClickHouse geographic types: Point, Ring, LineString, Polygon, MultiPoint, etc (stored as tuple/array types)
#[test]
fn clickhouse__create_table__geo_types__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE TABLE t (a Point, b Ring, c LineString, d Polygon)",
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
      (KeywordPoint "Point")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordRing "Ring")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (Identifier "LineString")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordPolygon "Polygon")))
  (RParen ")"))"#
  );
}
