use super::*;

#[test]
fn hive__logical_and__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__logical_or__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__unary_not__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "NOT flag",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (Whitespace " ")
  (Identifier "flag"))"#
  );
}

#[test]
fn hive__or_and_precedence__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
