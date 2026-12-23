use super::*;

#[test]
fn tsql__rowcount_big__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ROWCOUNT_BIG()",
    r#"(CallExpression
  (Identifier "ROWCOUNT_BIG")
  (LParen "(")
  (RParen ")"))"#
  );
}
