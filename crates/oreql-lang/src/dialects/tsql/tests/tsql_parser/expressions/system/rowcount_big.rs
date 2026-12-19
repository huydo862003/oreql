use super::*;

#[test]
fn tsql__expressions__rowcount_big__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ROWCOUNT_BIG()",
    r#"(CallExpression
  (Identifier "ROWCOUNT_BIG")
  (LParen "(")
  (RParen ")"))"#
  );
}
