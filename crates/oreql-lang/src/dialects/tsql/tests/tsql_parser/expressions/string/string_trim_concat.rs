use super::*;

#[test]
fn tsql__expressions__concat__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONCAT(first_name, ' ', last_name)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "first_name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "last_name")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__trim_leading_from__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRIM(LEADING '0' FROM code)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordLeading "LEADING")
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
fn tsql__expressions__ltrim_chars__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LTRIM(code, '0')",
    r#"(CallExpression
  (Identifier "LTRIM")
  (LParen "(")
  (Identifier "code")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}
