use super::*;

#[test]
fn postgres__date_trunc__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "DATE_TRUNC('month', d)",
    r#"(CallExpression
  (Identifier "DATE_TRUNC")
  (LParen "(")
  (StringLiteral
    (String "'month'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "d")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__datetime__extract__should_parse() {
  assert_expression!(
    PostgresDialect,
    "EXTRACT(MONTH FROM NOW())",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "MONTH")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (CallExpression
      (Whitespace " ")
      (Identifier "NOW")
      (LParen "(")
      (RParen ")")))
  (RParen ")"))"#
  );
}
