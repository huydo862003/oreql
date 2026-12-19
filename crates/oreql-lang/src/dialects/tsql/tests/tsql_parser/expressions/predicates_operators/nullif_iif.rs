use super::*;

#[test]
fn tsql__expressions__nullif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NULLIF(a, b)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__iif_is_null__should_parse() {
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
