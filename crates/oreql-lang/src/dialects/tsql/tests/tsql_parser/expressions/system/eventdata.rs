use super::*;

#[test]
fn tsql__expressions__eventdata__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EVENTDATA()",
    r#"(FunctionCall
  (Identifier "EVENTDATA")
  (LParen "(")
  (RParen ")"))"#
  );
}
