use super::*;

#[test]
fn tsql__expression__equality__should_parse() {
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
fn tsql__expression__less_than__should_parse() {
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
fn tsql__expression__greater_than__should_parse() {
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
fn tsql__expression__less_or_equal__should_parse() {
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
fn tsql__expression__greater_or_equal__should_parse() {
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
fn tsql__expression__not_equal__should_parse() {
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
