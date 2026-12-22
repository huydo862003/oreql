use super::*;

#[test]
fn tsql__string__reverse__should_parse() {
  assert_expression!(
    TsqlDialect,
    "REVERSE(col)",
    r#"(CallExpression
  (Identifier "REVERSE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
