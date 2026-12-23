use super::*;

#[test]
fn tsql__is__true__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a IS TRUE",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

#[test]
fn tsql__is__false__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a IS FALSE",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "FALSE")))"#
  );
}
