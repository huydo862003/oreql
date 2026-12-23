use super::*;

#[test]
fn tsql__eventdata__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EVENTDATA()",
    r#"(CallExpression
  (Identifier "EVENTDATA")
  (LParen "(")
  (RParen ")"))"#
  );
}
