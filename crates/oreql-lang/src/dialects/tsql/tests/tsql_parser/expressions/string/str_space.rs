use super::*;

#[test]
fn tsql__expressions__str__should_parse() {
  assert_expression!(
    TsqlDialect,
    "STR(123.45, 6, 1)",
    r#"(CallExpression
  (KeywordText "STR")
  (LParen "(")
  (NumberLiteral
    (Number "123.45"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "6"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__space__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SPACE(5)",
    r#"(CallExpression
  (Identifier "SPACE")
  (LParen "(")
  (NumberLiteral
    (Number "5"))
  (RParen ")"))"#
  );
}
