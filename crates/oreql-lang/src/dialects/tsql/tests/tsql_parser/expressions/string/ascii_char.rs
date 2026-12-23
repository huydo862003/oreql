use super::*;

#[test]
fn tsql__ascii__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ASCII('A')",
    r#"(CallExpression
  (Identifier "ASCII")
  (LParen "(")
  (StringLiteral
    (String "'A'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__char__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CHAR(65)",
    r#"(CallExpression
  (KeywordChar "CHAR")
  (LParen "(")
  (NumberLiteral
    (Number "65"))
  (RParen ")"))"#
  );
}
