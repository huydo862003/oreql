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
