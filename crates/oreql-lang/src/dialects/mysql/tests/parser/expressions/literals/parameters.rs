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

#[test]
fn mysql__parameters__multi_placeholder__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a = ? AND b = ?",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (PlaceholderExpression
      (Whitespace " ")
      (Question "?")))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (PlaceholderExpression
      (Whitespace " ")
      (Question "?"))))"#
  );
}

#[test]
fn mysql__parameters__question_mark_multi__should_parse() {
  assert_expression!(
    MysqlDialect,
    "? + ?",
    r#"(BinaryExpression
  (PlaceholderExpression
    (Question "?"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (PlaceholderExpression
    (Whitespace " ")
    (Question "?")))"#
  );
}
