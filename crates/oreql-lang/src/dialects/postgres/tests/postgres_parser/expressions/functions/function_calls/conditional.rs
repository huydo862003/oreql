use super::*;

/// COALESCE function
#[test]
fn postgres__function_calls__coalesce__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COALESCE(a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// NULLIF function
#[test]
fn postgres__function_calls__nullif__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NULLIF(a, b)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// GREATEST function
#[test]
fn postgres__function_calls__greatest__should_parse() {
  assert_expression!(
    PostgresDialect,
    "GREATEST(a, b, c)",
    r#"(CallExpression
  (Identifier "GREATEST")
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

/// LEAST function
#[test]
fn postgres__function_calls__least__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LEAST(a, b)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
