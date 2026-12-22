use super::*;

/// Spark STACK(n, expr1, expr2) generate n-row result
#[test]
fn spark__stack__should_parse() {
  assert_expression!(
    SparkDialect,
    "STACK(2, 'a', 1, 'b', 2)",
    r#"(CallExpression
  (Identifier "STACK")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

/// Spark JSON_TUPLE(json_col, key1, key2) multi-key JSON extraction
#[test]
fn spark__json_tuple__should_parse() {
  assert_expression!(
    SparkDialect,
    "JSON_TUPLE(json_col, 'key1', 'key2')",
    r#"(CallExpression
  (Identifier "JSON_TUPLE")
  (LParen "(")
  (Identifier "json_col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'key1'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'key2'"))
  (RParen ")"))"#
  );
}

/// Spark MEASURE(expr) measure aggregate
#[test]
fn spark__measure__should_parse() {
  assert_expression!(
    SparkDialect,
    "MEASURE(SUM(val))",
    r#"(CallExpression
  (Identifier "MEASURE")
  (LParen "(")
  (CallExpression
    (Identifier "SUM")
    (LParen "(")
    (Identifier "val")
    (RParen ")"))
  (RParen ")"))"#
  );
}
