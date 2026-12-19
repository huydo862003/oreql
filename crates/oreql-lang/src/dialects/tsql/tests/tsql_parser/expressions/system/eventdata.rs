use super::*;

#[test]
fn tsql__expressions__eventdata__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EVENTDATA()",
    r#"(CallExpression
  (Identifier "EVENTDATA")
  (LParen "(")
  (RParen ")"))"#
  );
}
