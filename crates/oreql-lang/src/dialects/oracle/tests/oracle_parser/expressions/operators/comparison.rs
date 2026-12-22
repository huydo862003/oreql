use super::*;

#[test]
fn oracle__comparison__not_equal_bang__should_parse() {
  assert_expression!(
    OracleDialect,
    "a != b",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (Neq "!="))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn oracle__comparison__equality__should_parse() {
  assert_expression!(
    OracleDialect,
    "a = 1",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

#[test]
fn oracle__comparison__less_than__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__comparison__greater_than__should_parse() {
  assert_expression!(
    OracleDialect,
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

#[test]
fn oracle__comparison__not_equal_diamond__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__comparison__logical_and__should_parse() {
  assert_expression!(
    OracleDialect,
    "a AND b",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn oracle__comparison__logical_or__should_parse() {
  assert_expression!(
    OracleDialect,
    "a OR b",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
