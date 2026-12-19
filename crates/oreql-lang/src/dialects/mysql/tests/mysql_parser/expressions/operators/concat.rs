use super::*;

/* string concatenation via CONCAT function */

/// CONCAT function call for string concatenation (MySQL uses CONCAT, not || operator)
#[test]
fn mysql__concat__function_call__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CONCAT(a, b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// DPipe || operator as logical OR
#[test]
fn mysql__concat__dpipe_as_or__should_parse() {
  assert_expression!(
    MysqlDialect,
    "x || y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/// CONCAT with three arguments
#[test]
fn mysql__concat__three_args__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CONCAT(a, b, c)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}
