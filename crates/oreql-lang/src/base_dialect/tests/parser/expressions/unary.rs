use super::*;

/// Unary prefix operator
#[test]
fn base__unary__unary_negation__should_parse() {
  assert_expression!(
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

/// NOT prefix operator
#[test]
fn base__unary__not_prefix__should_parse() {
  assert_expression!(
    "NOT a AND b",
    r#"(BinaryExpression
  (UnaryExpression
    (Operator
      (KeywordNot "NOT"))
    (Whitespace " ")
    (Identifier "a"))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn base__unary__other__should_parse() {
  assert_expression!(
    "NOT (a > 0 AND b < 10)",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (BinaryExpression
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (Operator
        (Whitespace " ")
        (KeywordAnd "AND"))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "b")
        (Operator
          (Whitespace " ")
          (Lt "<"))
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))))
    (RParen ")")))"#
  );
}
