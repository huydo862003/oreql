use super::*;

/// COLLATE expression
#[test]
fn postgres__collate__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    r#"name COLLATE "en_US""#,
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (KeywordCollate "COLLATE"))
  (Whitespace " ")
  (Identifier "\"en_US\""))"#
  );
}
