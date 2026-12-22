use super::*;

#[test]
fn mysql__expr__null_safe_equal__should_parse() {
  assert_expression!(
    "1 <=> NULL",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "1"))
  (Operator
    (Whitespace " ")
    (NullSafeEq "<=>"))
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn mysql__null_safe_equal__null__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a <=> NULL",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (NullSafeEq "<=>"))
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn mysql__null_safe_equal__expr__should_parse() {
  assert_expression!(
    MysqlDialect,
    "(a + b) <=> 0",
    r#"(BinaryExpression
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
  (Operator
    (Whitespace " ")
    (NullSafeEq "<=>"))
  (NumberLiteral
    (Whitespace " ")
    (Number "0")))"#
  );
}
