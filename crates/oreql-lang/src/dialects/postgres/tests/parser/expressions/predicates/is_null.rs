use super::*;

#[test]
fn postgres__is_null__not_null_expr__should_parse() {
  assert_expression!(
    PostgresDialect,
    "(a + b) IS NOT NULL",
    r#"(IsExpression
  (ParenExpression
    (LParen "(")
    (BinaryExpression
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "b"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
