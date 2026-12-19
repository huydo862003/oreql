use super::*;

#[test]
fn tsql__expressions__quotename__should_parse() {
  assert_expression!(
    TsqlDialect,
    "QUOTENAME('my col', '[')",
    r#"(FunctionCall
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
fn tsql__expressions__replicate__should_parse() {
  assert_expression!(
    TsqlDialect,
    "REPLICATE('*', 5)",
    r#"(FunctionCall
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
