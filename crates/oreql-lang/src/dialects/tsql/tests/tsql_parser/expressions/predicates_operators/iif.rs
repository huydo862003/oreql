use super::*;

#[test]
fn tsql__iif__with_is_null_condition__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IIF(a IS NULL, 0, a)",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (IsExpression
    (Identifier "a")
    (Whitespace " ")
    (KeywordIs "IS")
    (NullLiteral
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__iif__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IIF(a > 0, 1, 0)",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__iif__with_gte_condition__should_parse() {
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
