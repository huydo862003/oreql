use super::*;

#[test]
fn hive__array_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
