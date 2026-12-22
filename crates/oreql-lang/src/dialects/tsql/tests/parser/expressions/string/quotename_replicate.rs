use super::*;

#[test]
fn tsql__string__quotename__should_parse() {
  assert_expression!(
    TsqlDialect,
    "QUOTENAME(col)",
    r#"(CallExpression
  (Identifier "QUOTENAME")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
