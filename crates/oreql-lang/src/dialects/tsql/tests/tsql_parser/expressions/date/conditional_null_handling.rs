use super::*;

#[test]
fn tsql__expressions__isnull_nullif__should_parse() {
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

#[test]
fn tsql__expressions__iif_gte__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IIF(x >= 10, 'high', 'low')",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gte ">="))
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'high'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'low'"))
  (RParen ")"))"#
  );
}
