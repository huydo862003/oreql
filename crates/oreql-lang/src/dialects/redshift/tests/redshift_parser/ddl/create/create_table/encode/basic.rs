use super::*;

#[test]
fn redshift__create_table__encode__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT ENCODE delta, name VARCHAR(100) ENCODE lzo)",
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
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "delta")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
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
      (Identifier "lzo")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a VARCHAR ENCODE AUTO, b INT ENCODE AUTO)",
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
      (KeywordVarchar "VARCHAR"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (KeywordAuto "AUTO")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (KeywordAuto "AUTO")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_raw__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE RAW)",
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
      (Identifier "RAW")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__multiple_encode_columns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE DELTA, b VARCHAR(100) ENCODE LZO, c BIGINT ENCODE AZ64)",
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "AZ64")))
  (RParen ")"))"#
  );
}
