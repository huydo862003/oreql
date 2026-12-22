use super::*;

/// Databricks ARRAY_COMPACT(arr): removes NULLs from an array
#[test]
fn databricks__expr__array_compact__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "ARRAY_COMPACT(ARRAY(1, NULL, 2))",
    r#"(CallExpression
  (Identifier "ARRAY_COMPACT")
  (LParen "(")
  (ArrayExpression
    (KeywordArray "ARRAY")
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NullLiteral
      (Whitespace " ")
      (KeywordNull "NULL"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Databricks MAP_FROM_ARRAYS(keys, values): creates a map from key/value arrays
#[test]
fn databricks__expr__map_from_arrays__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "MAP_FROM_ARRAYS(ARRAY(1,2), ARRAY('a','b'))",
    r#"(CallExpression
  (Identifier "MAP_FROM_ARRAYS")
  (LParen "(")
  (ArrayExpression
    (KeywordArray "ARRAY")
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Number "2"))
    (RParen ")"))
  (Comma ",")
  (ArrayExpression
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (LParen "(")
    (StringLiteral
      (String "'a'"))
    (Comma ",")
    (StringLiteral
      (String "'b'"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Databricks TRANSFORM(arr, x -> expr): transforms array elements with a lambda
#[test]
fn databricks__expr__transform__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TRANSFORM(arr, x -> x + 1)",
    r#"(CallExpression
  (Identifier "TRANSFORM")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (RParen ")"))"#
  );
}

/// Databricks FILTER(arr, x -> predicate): filters array elements with a lambda
#[test]
fn databricks__expr__filter__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "FILTER(arr, x -> x > 0)",
    r#"(CallExpression
  (KeywordFilter "FILTER")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (RParen ")"))"#
  );
}

/// Databricks AGGREGATE(arr, init, (acc, x) -> expr): fold/reduce over array with lambda
#[test]
fn databricks__expr__aggregate__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "AGGREGATE(arr, 0, (acc, x) -> acc + x)",
    r#"(CallExpression
  (Identifier "AGGREGATE")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "acc")
      (Comma ",")
      (Whitespace " ")
      (Identifier "x")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "acc")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "x")))
  (RParen ")"))"#
  );
}

/// Databricks VARIANT_EXPLODE lateral explode: parsed as CallExpression
#[test]
fn databricks__expr__variant_explode__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "VARIANT_EXPLODE(v)",
    r#"(CallExpression
  (Identifier "VARIANT_EXPLODE")
  (LParen "(")
  (Identifier "v")
  (RParen ")"))"#
  );
}
