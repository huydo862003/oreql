use super::*;

#[test]
fn redshift__less_than__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
fn redshift__greater_than__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
fn redshift__not_equal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

#[test]
fn redshift__not_equal_bang__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a != b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Neq "!="))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn redshift__less_than_or_equal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
fn redshift__greater_than_or_equal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
fn redshift__logical_and__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a AND b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn redshift__logical_or__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a OR b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn redshift__unary_not__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NOT a",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (Whitespace " ")
  (Identifier "a"))"#
  );
}
