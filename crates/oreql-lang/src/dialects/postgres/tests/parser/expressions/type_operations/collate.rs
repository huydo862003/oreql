use super::*;

#[test]
fn postgres__collate__with_expr__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name COLLATE \"en_US\"",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (KeywordCollate "COLLATE"))
  (Whitespace " ")
  (Identifier "\"en_US\""))"#
  );
}

#[test]
fn postgres__collate__compare__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a COLLATE \"de_DE\" < b COLLATE \"de_DE\"",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (KeywordCollate "COLLATE"))
    (Whitespace " ")
    (Identifier "\"de_DE\""))
  (Operator
    (Whitespace " ")
    (Lt "<"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (KeywordCollate "COLLATE"))
    (Whitespace " ")
    (Identifier "\"de_DE\"")))"#
  );
}
