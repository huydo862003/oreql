use super::*;

/// Spark ARRAY(1, 2, 3) constructor produces ArrayExpression
#[test]
fn spark__expr__array_literal__function_form__should_parse() {
  assert_expression!(
    SparkDialect,
    "ARRAY(1, 2, 3)",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LParen "(")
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
  (RParen ")"))"#
  );
}
