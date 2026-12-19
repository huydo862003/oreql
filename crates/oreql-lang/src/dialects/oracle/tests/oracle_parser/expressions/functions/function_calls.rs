use super::*;

#[test]
fn oracle__function_calls__coalesce__should_parse() {
  assert_expression!(
    OracleDialect,
    "coalesce(a, b, c)",
    r#"(CallExpression
  (Identifier "coalesce")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}
