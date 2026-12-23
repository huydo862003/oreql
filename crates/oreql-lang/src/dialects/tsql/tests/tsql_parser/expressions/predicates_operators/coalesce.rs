use super::*;

#[test]
fn tsql__coalesce__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COALESCE(a, b, 0)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__coalesce__with_nullif__should_parse() {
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
fn tsql__coalesce__null_first__should_parse() {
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
