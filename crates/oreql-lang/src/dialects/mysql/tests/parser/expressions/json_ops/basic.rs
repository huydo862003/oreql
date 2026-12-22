use super::*;

/// MySQL json_col -> '$.path' JSON_EXTRACT returning JSON node
#[test]
fn mysql__json__arrow_operator__should_parse() {
  assert_expression!(
    MysqlDialect,
    "doc -> '$.name'",
    r#"(JsonAccessExpression
  (Identifier "doc")
  (Whitespace " ")
  (Arrow "->")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'")))"#
  );
}

/// MySQL json_col ->> '$.path' JSON_UNQUOTE(JSON_EXTRACT) returning string
#[test]
fn mysql__json__double_arrow_operator__should_parse() {
  assert_expression!(
    MysqlDialect,
    "doc ->> '$.name'",
    r#"(JsonAccessTextExpression
  (Identifier "doc")
  (Whitespace " ")
  (DArrow "->>")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'")))"#
  );
}
