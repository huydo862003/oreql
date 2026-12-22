use super::*;

#[test]
fn tsql__system__type_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TYPE_ID('INT')",
    r#"(CallExpression
  (Identifier "TYPE_ID")
  (LParen "(")
  (StringLiteral
    (String "'INT'"))
  (RParen ")"))"#
  );
}
