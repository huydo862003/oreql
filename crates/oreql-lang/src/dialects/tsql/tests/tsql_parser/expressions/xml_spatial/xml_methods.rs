use super::*;

#[test]
fn tsql__expressions__xml_value_method__should_parse() {
  assert_expression!(
    TsqlDialect,
    "doc.value('(/Root/Item/@id)[1]', 'INT')",
    r#"(CallExpression
  (DotExpression
    (Identifier "doc")
    (Dot ".")
    (KeywordValue "value"))
  (LParen "(")
  (StringLiteral
    (String "'(/Root/Item/@id)[1]'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'INT'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__xml_exist_method__should_parse() {
  assert_expression!(
    TsqlDialect,
    "doc.exist('/Root/Item')",
    r#"(CallExpression
  (DotExpression
    (Identifier "doc")
    (Dot ".")
    (Identifier "exist"))
  (LParen "(")
  (StringLiteral
    (String "'/Root/Item'"))
  (RParen ")"))"#
  );
}
