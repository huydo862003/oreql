use super::*;

#[test]
fn duckdb__expr__arithmetic__add__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "1 + 2",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "1"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__subtract__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "5 - 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "5"))
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__power__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "2 ** 10",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "2"))
  (Operator
    (Whitespace " ")
    (DStar "**"))
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__modulo__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "7 % 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "7"))
  (Operator
    (Whitespace " ")
    (Percent "%"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__integer_div__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "7 // 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "7"))
  (Operator
    (Whitespace " ")
    (DSlash "//"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__unary_minus__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__string_concat__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a || b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__bit_shift_left__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a << b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DLt "<<"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__bit_shift_right__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a >> b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DGt ">>"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__bitwise_and__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a & b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Amp "&"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__bitwise_or__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a | b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Pipe "|"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__bitwise_xor__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a ^ b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Caret "^"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__arithmetic__bitwise_not__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "~a",
    r#"(UnaryExpression
  (Operator
    (Tilde "~"))
  (Identifier "a"))"#
  );
}
