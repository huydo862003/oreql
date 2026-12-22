use super::*;

#[test]
fn hive__nvl__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "NVL(a, 0)",
    r#"(CallExpression
  (Identifier "NVL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
