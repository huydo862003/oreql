use super::*;

#[test]
fn redshift__create_table__encode_delta__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE DELTA)",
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
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "DELTA")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_delta32k__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE DELTA32K)",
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
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "DELTA32K")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_runlength__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a VARCHAR(50) ENCODE RUNLENGTH)",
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
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")")))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "RUNLENGTH")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_lzo__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a VARCHAR(100) ENCODE LZO)",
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
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "LZO")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_zstd__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a VARCHAR(100) ENCODE ZSTD)",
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
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "ZSTD")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_az64__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE AZ64)",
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
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "AZ64")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_bytedict__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a VARCHAR(50) ENCODE BYTEDICT)",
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
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")")))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "BYTEDICT")))
  (RParen ")"))"#
  );
}
