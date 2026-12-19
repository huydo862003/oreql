use super::*;

#[test]
fn tsql__expressions__round_truncate__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ROUND(val, 2, 1)",
    r#"(CallExpression
  (Identifier "ROUND")
  (LParen "(")
  (Identifier "val")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
