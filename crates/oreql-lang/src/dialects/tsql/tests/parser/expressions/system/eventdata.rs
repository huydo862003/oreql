use super::*;

#[test]
fn tsql__expressions__system__eventdata__alt__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EVENTDATA().value('(/EVENT_INSTANCE/EventType)[1]', 'nvarchar(100)')",
    r#"(CallExpression
  (DotExpression
    (CallExpression
      (Identifier "EVENTDATA")
      (LParen "(")
      (RParen ")"))
    (Dot ".")
    (KeywordValue "value"))
  (LParen "(")
  (StringLiteral
    (String "'(/EVENT_INSTANCE/EventType)[1]'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'nvarchar(100)'"))
  (RParen ")"))"#
  );
}
