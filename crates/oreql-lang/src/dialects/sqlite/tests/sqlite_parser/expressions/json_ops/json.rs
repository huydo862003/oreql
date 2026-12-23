use super::*;

/* json_extract function */

/// json_extract function call with path argument
#[test]
fn sqlite__json_extract_function__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "json_extract(data, '$.name')",
    r#"(CallExpression
  (Identifier "json_extract")
  (LParen "(")
  (KeywordData "data")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/* arrow operator */

/// Arrow operator for JSON path extraction
#[test]
fn sqlite__json_arrow_operator__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "data -> '$.name'",
    r#"(LambdaExpression
  (KeywordData "data")
  (Whitespace " ")
  (Arrow "->")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'")))"#
  );
}

/* double arrow operator */

/// Double arrow JSON extraction operator
#[test]
fn sqlite__json_double_arrow_operator__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "data ->> '$.name'",
    r#"(KeywordData "data")"#
  );
}
