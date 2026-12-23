use super::*;

#[test]
fn hive__addition__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x + y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__subtraction__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x - y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__multiplication__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x * y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Star "*"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__division__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x / y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Slash "/"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__modulo__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x % y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Percent "%"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__unary_minus__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

#[test]
fn hive__arithmetic_precedence__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "a + b * c - d / e",
    r#"(BinaryExpression
  (BinaryExpression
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
      (Identifier "c")))
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "d")
    (Operator
      (Whitespace " ")
      (Slash "/"))
    (Whitespace " ")
    (Identifier "e")))"#
  );
}

#[test]
fn hive__unary_plus__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}
