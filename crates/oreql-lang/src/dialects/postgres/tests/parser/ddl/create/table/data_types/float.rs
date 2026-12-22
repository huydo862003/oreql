use super::*;

#[test]
fn postgres__create_table__float_column__should_parse() {
  assert_tree!(
    PostgresDialect,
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

/// DOUBLE PRECISION: multi-word keyword type distinct from DOUBLE
#[test]
fn postgres__create_table__double_precision_column__should_parse() {
  assert_tree!(
    PostgresDialect,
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

/// Postgres DECFLOAT decimal floating point type
#[test]
fn postgres__create_table__decfloat_column__should_parse() {
  assert_tree!(
    PostgresDialect,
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

/// DECFLOAT(p) with precision parameter
#[test]
fn postgres__create_table__decfloat_precision_column__should_parse() {
  assert_tree!(
    PostgresDialect,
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
