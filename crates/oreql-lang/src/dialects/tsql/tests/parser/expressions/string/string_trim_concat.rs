use super::*;

#[test]
fn tsql__concat__basic__should_parse() {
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
fn tsql__trim_leading_from__basic__should_parse() {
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
