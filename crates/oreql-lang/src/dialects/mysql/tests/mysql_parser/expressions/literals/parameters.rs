use super::*;

/// ? placeholder parameter
#[test]
fn mysql__parameters__placeholder__should_parse() {
  assert_expression!(
    MysqlDialect,
    "id = ?",
    r#"(BinaryExpression
  (Identifier "id")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (PlaceholderExpression
    (Whitespace " ")
    (Question "?")))"#
  );
}
