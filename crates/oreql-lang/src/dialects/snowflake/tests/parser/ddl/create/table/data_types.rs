use super::*;

/// Snowflake BYTEINT integer type alias
#[test]
fn snowflake__create_table__byteint__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (col BYTEINT)",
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
      (KeywordByteint "BYTEINT")))
  (RParen ")"))"#
  );
}

/// Snowflake DECFLOAT exact decimal floating-point type
#[test]
fn snowflake__create_table__decfloat__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (col DECFLOAT)",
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
      (KeywordDecfloat "DECFLOAT")))
  (RParen ")"))"#
  );
}

/// Snowflake VECTOR(INT, dimension) vector type
#[test]
fn snowflake__create_table__vector_type__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (col VECTOR(INT, 128))",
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
      (KeywordVector "VECTOR")
      (DataTypeParameter
        (LParen "(")
        (KeywordInt "INT")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "128"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Snowflake ARRAY(element_type) typed array: parsed as KeywordArray + DataTypeParameter
#[test]
fn snowflake__create_table__typed_array__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (col ARRAY(VARCHAR))",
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
        (KeywordVarchar "VARCHAR")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Snowflake MAP(key_type, value_type) typed map
#[test]
fn snowflake__create_table__typed_map__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (col MAP(VARCHAR, NUMBER))",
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
        (KeywordNumber "NUMBER")
        (RParen ")"))))
  (RParen ")"))"#
  );
}
