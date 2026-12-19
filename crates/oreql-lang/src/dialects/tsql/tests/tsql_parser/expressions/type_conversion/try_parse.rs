use super::*;

#[test]
fn tsql__expressions__try_parse__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_PARSE('2026-01-01' AS DATE USING 'en-US')",
    r#"(CastExpression
  (KeywordTryParse "TRY_PARSE")
  (LParen "(")
  (StringLiteral
    (String "'2026-01-01'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordDate "DATE"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (StringLiteral
    (Whitespace " ")
    (String "'en-US'"))
  (RParen ")"))"#
  );
}
