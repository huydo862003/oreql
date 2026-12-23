use super::*;

/// FLOAT column type - ISO SQL E011-04
#[test]
fn base__create_table__float_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (x FLOAT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (RParen ")"))"#
  );
}

/// REAL column type - ISO SQL E011-05
#[test]
fn base__create_table__real_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (x REAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordReal "REAL")))
  (RParen ")"))"#
  );
}

/// DOUBLE PRECISION column type - ISO SQL E011-05
#[test]
fn base__create_table__double_precision_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (x DOUBLE PRECISION)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordDoublePrecision "DOUBLE PRECISION")))
  (RParen ")"))"#
  );
}

/// DOUBLE column type - distinct from DOUBLE PRECISION
#[test]
fn base__create_table__double_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (x DOUBLE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (RParen ")"))"#
  );
}

/// FLOAT4 column type - 4-byte float alias used in Postgres, MySQL, Redshift
#[test]
fn base__create_table__float4_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (x FLOAT4)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat4 "FLOAT4")))
  (RParen ")"))"#
  );
}

/// FLOAT8 column type - 8-byte float alias used in Postgres, MySQL, Redshift
#[test]
fn base__create_table__float8_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (x FLOAT8)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat8 "FLOAT8")))
  (RParen ")"))"#
  );
}

/// DECFLOAT column type
#[test]
fn base__create_table__decfloat_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (amount DECFLOAT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "amount")
    (DataType
      (Whitespace " ")
      (KeywordDecfloat "DECFLOAT")))
  (RParen ")"))"#
  );
}

/// DECFLOAT(p) column type - with precision
#[test]
fn base__create_table__decfloat_precision_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (amount DECFLOAT(16))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "amount")
    (DataType
      (Whitespace " ")
      (KeywordDecfloat "DECFLOAT")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "16"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
