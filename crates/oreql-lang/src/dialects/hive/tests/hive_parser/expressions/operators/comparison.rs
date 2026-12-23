use super::*;

#[test]
fn hive__not_equal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x <> y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Neq "<>"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__less_than_equal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x <= y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Lte "<="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__greater_than_equal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x >= y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gte ">="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__equality__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x = y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__less_than__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x < y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Lt "<"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__greater_than__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x > y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}
