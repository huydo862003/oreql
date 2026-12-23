use super::*;

#[test]
fn tsql__isnull__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISNULL(a, 0)",
    r#"(CallExpression
  (KeywordIsnull "ISNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__isnumeric__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISNUMERIC('123')",
    r#"(CallExpression
  (Identifier "ISNUMERIC")
  (LParen "(")
  (StringLiteral
    (String "'123'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__isnull__with_nullif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISNULL(NULLIF(a, 0), 1)",
    r#"(CallExpression
  (KeywordIsnull "ISNULL")
  (LParen "(")
  (CallExpression
    (Identifier "NULLIF")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))
    (RParen ")"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
