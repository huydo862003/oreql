use super::*;

#[test]
fn tsql__choose__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CHOOSE(2, 'a', 'b', 'c')",
    r#"(CallExpression
  (Identifier "CHOOSE")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'c'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__parse_using__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "PARSE('2026-01-01' AS DATE USING 'en-US')",
    r#"(CallExpression
  (KeywordParse "PARSE")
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
