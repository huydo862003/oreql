use super::*;

/// COALESCE returns first non-null argument
#[test]
fn postgres__function_calls__conditional__coalesce__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COALESCE(a, b, 0)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// NULLIF returns null when two arguments are equal
#[test]
fn postgres__function_calls__conditional__nullif__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NULLIF(a, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
