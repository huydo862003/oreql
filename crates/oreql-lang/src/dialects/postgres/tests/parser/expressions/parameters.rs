use super::*;

/// Positional parameter $1
#[test]
fn postgres__parameters__dollar_param__should_parse() {
  assert_expression!(
    PostgresDialect,
    "$1",
    r#"(PositionalParameter
  (Parameter "$1"))"#
  );
}

/// Positional parameter with typecast
#[test]
fn postgres__parameters__dollar_param_with_typecast__should_parse() {
  assert_expression!(
    PostgresDialect,
    "$1::INTEGER",
    r#"(TypeCastExpression
  (PositionalParameter
    (Parameter "$1"))
  (DColon "::")
  (DataType
    (KeywordInteger "INTEGER")))"#
  );
}

/// Positional parameter in comparison
#[test]
fn postgres__parameters__dollar_param_in_comparison__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x = $1",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (PositionalParameter
    (Whitespace " ")
    (Parameter "$1")))"#
  );
}
