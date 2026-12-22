use super::*;

/// ClickHouse `[1, 2, 3]` shorthand array literal (without ARRAY keyword)
#[test]
fn clickhouse__expr__array_literal__bracket_form__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "[1, 2, 3]",
    r#"(ArrayExpression
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RBracket "]"))"#
  );
}

/// ClickHouse `[1,2] || 3` array element append (DPipe as infix on array literal)
#[test]
fn clickhouse__expr__array_append__dpipe__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "[1,2] || 3",
    r#"(BinaryExpression
  (ArrayExpression
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Number "2"))
    (RBracket "]"))
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

/// ClickHouse arrayWithConstant function to create array
#[test]
fn clickhouse__expr__array_literal__function_form__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "arrayWithConstant(3, 'x')",
    r#"(CallExpression
  (Identifier "arrayWithConstant")
  (LParen "(")
  (NumberLiteral
    (Number "3"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'x'"))
  (RParen ")"))"#
  );
}
