use super::*;

#[test]
fn postgres__round__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ROUND(x, 2)",
    r#"(CallExpression
  (Identifier "ROUND")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__abs__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ABS(x)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__floor__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "FLOOR(x)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__ceil__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CEIL(x)",
    r#"(CallExpression
  (Identifier "CEIL")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__power__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "POWER(x, 2)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__sqrt__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SQRT(x)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}
