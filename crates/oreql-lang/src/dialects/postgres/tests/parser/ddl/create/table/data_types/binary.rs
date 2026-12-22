use super::*;

#[test]
fn postgres__create_table__blob_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (image BLOB)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "image")
    (DataType
      (Whitespace " ")
      (KeywordBlob "BLOB")))
  (RParen ")"))"#
  );
}

/// NUMERIC(p, s) column type: maps to KeywordDecimal in tokenizer
#[test]
fn postgres__create_table__binary_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (hash BINARY(32))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "hash")
    (DataType
      (Whitespace " ")
      (KeywordBinary "BINARY")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "32"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// INT alias: distinct kind from INTEGER
#[test]
fn postgres__create_table__varbinary_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (payload VARBINARY(256))",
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
      (KeywordVarbinary "VARBINARY")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "256"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
