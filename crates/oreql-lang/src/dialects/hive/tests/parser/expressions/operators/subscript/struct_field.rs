use super::*;

#[test]
fn hive__struct_field__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "named_struct('x', 1, 'y', 2)",
    r#"(CallExpression
  (Identifier "named_struct")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'y'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}
