use super::*;

#[test]
fn tsql__expressions__json_array__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_ARRAY(1, 'a', NULL NULL ON NULL)",
    r#"(CallExpression
  (KeywordJsonArray "JSON_ARRAY")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL"))
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordNull "NULL")
  (RParen ")"))"#
  );
}
