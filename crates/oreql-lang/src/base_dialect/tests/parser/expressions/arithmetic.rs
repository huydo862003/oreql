use super::*;

/// Binary expression with left associativity
#[test]
fn base__arithmetic__binary_addition_left_assoc__should_parse() {
  assert_expression!(
    "a + b + c",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "b"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (Whitespace " ")
  (Identifier "c"))"#
  );
}

/// Multiplication binds tighter than addition
#[test]
fn base__arithmetic__precedence_mul_over_add__should_parse() {
  assert_expression!(
    "a + b * c",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (Star "*"))
    (Whitespace " ")
    (Identifier "c")))"#
  );
}

/// String concatenation with || (SQL standard E021-07)
#[test]
fn base__arithmetic__string_concat__should_parse() {
  assert_expression!(
    "a || b || c",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (DPipe "||"))
    (Whitespace " ")
    (Identifier "b"))
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (Whitespace " ")
  (Identifier "c"))"#
  );
}

/// Chained comparison with mixed precedence
#[test]
fn base__arithmetic__complex_precedence__should_parse() {
  assert_expression!(
    "a + b > c AND d",
    r#"(BinaryExpression
  (BinaryExpression
    (BinaryExpression
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "b"))
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (Whitespace " ")
    (Identifier "c"))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "d"))"#
  );
}
