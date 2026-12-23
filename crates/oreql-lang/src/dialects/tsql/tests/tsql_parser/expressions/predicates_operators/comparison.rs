use super::*;

#[test]
fn tsql__equality__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a = b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn tsql__less_than__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a < b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Lt "<"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn tsql__greater_than__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a > b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn tsql__less_or_equal__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a <= b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Lte "<="))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn tsql__greater_or_equal__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a >= b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Gte ">="))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn tsql__not_equal__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a <> b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Neq "<>"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
