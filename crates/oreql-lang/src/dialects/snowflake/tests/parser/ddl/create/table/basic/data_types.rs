use super::*;

/// Snowflake dialect-specific data types
#[test]
fn snowflake__create_table__data_types__should_parse() {
  // NUMBER(p,s), BOOLEAN, DATE, VARIANT, TIMESTAMP_NTZ
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (a NUMBER(10, 2), b BOOLEAN, c DATE, d VARIANT, e TIMESTAMP_NTZ)",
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
      (KeywordNumber "NUMBER")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordVariant "VARIANT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordTimestampNtz "TIMESTAMP_NTZ")))
  (RParen ")"))"#
  );
}
