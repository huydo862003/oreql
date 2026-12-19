use super::*;

/// MySQL JSON extract operator ->
#[test]
fn mysql__json__arrow__should_parse() {
  assert_expression!(
    MysqlDialect,
    "col->'key'",
    r#"(JsonAccessExpression
  (Identifier "col")
  (Arrow "->")
  (StringLiteral
    (String "'key'")))"#
  );
}

/// MySQL JSON unquote+extract operator ->>
#[test]
fn mysql__json__double_arrow__should_parse() {
  assert_expression!(
    MysqlDialect,
    "col->>'key'",
    r#"(JsonAccessTextExpression
  (Identifier "col")
  (DArrow "->>")
  (StringLiteral
    (String "'key'")))"#
  );
}
