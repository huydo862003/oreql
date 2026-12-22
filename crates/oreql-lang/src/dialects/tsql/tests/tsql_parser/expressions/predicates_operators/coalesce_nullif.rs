use super::*;

#[test]
fn tsql__expressions__coalesce_nullif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COALESCE(NULLIF(a, ''), 'default')",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (CallExpression
    (Identifier "NULLIF")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "''"))
    (RParen ")"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'default'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__coalesce_null_first__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COALESCE(NULL, a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (NullLiteral
    (KeywordNull "NULL"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
