use super::*;

#[test]
fn tsql__expressions__col_length__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COL_LENGTH('dbo.t', 'name')",
    r#"(CallExpression
  (Identifier "COL_LENGTH")
  (LParen "(")
  (StringLiteral
    (String "'dbo.t'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'name'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__col_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COL_NAME(OBJECT_ID('dbo.t'), 1)",
    r#"(CallExpression
  (Identifier "COL_NAME")
  (LParen "(")
  (CallExpression
    (Identifier "OBJECT_ID")
    (LParen "(")
    (StringLiteral
      (String "'dbo.t'"))
    (RParen ")"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
