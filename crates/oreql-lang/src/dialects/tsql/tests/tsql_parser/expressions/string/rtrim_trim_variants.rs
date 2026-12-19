use super::*;

#[test]
fn tsql__expressions__rtrim_chars__should_parse() {
  assert_expression!(
    TsqlDialect,
    "RTRIM(code, '0')",
    r#"(CallExpression
  (Identifier "RTRIM")
  (LParen "(")
  (Identifier "code")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__trim_trailing_from__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRIM(TRAILING '0' FROM code)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordTrailing "TRAILING")
    (StringLiteral
      (Whitespace " ")
      (String "'0'"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "code"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__trim_both_from__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRIM(BOTH ' ' FROM code)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordBoth "BOTH")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "code"))
  (RParen ")"))"#
  );
}
