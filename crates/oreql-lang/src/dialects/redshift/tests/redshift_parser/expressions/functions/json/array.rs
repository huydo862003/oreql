use super::*;

#[test]
fn redshift__array_flatten__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ARRAY_FLATTEN(col)",
    r#"(CallExpression
  (Identifier "ARRAY_FLATTEN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__array_concat__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ARRAY_CONCAT(a, b)",
    r#"(CallExpression
  (Identifier "ARRAY_CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__array_contains__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ARRAY_CONTAINS(arr, 1)",
    r#"(CallExpression
  (Identifier "ARRAY_CONTAINS")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__subarray__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUBARRAY(arr, 1, 3)",
    r#"(CallExpression
  (Identifier "SUBARRAY")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__get_array_length__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "GET_ARRAY_LENGTH(arr)",
    r#"(CallExpression
  (Identifier "GET_ARRAY_LENGTH")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}
