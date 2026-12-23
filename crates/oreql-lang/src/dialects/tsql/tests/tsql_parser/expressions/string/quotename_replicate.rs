use super::*;

#[test]
fn tsql__quotename__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "QUOTENAME('my col', '[')",
    r#"(CallExpression
  (Identifier "QUOTENAME")
  (LParen "(")
  (StringLiteral
    (String "'my col'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'['"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__replicate__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "REPLICATE('*', 5)",
    r#"(CallExpression
  (Identifier "REPLICATE")
  (LParen "(")
  (StringLiteral
    (String "'*'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}
