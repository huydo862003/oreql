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
fn postgres__extract__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "EXTRACT(YEAR FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}
