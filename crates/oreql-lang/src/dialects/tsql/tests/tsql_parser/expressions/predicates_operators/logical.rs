use super::*;

#[test]
fn tsql__expression__logical_and__should_parse() {
  assert_expression!(
    TsqlDialect,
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
fn tsql__expression__logical_or__should_parse() {
  assert_expression!(
    TsqlDialect,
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
fn tsql__expression__logical_not__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NOT flag",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (Whitespace " ")
  (Identifier "flag"))"#
  );
}

#[test]
fn tsql__unary_plus__should_parse() {
  assert_expression!(
    TsqlDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}

#[test]
fn tsql__or_and_precedence__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a OR b AND c",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (KeywordAnd "AND"))
    (Whitespace " ")
    (Identifier "c")))"#
  );
}
