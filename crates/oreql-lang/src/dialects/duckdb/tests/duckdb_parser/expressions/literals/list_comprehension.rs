use super::*;

#[test]
fn duckdb__expr__list_comprehension__basic__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[x + 1 FOR x IN arr]",
    r#"(ListComprehensionExpression
  (LBracket "[")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "arr")
  (RBracket "]"))"#
  );
}

#[test]
fn duckdb__expr__list_comprehension__with_filter__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[x FOR x IN arr IF x > 0]",
    r#"(ListComprehensionExpression
  (LBracket "[")
  (Identifier "x")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "arr")
  (Whitespace " ")
  (KeywordIf "IF")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RBracket "]"))"#
  );
}

#[test]
fn duckdb__expr__list_comprehension__nested__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[x + y FOR x IN a FOR y IN b]",
    r#"(ListComprehensionExpression
  (LBracket "[")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "y"))
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "y")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "b")
  (RBracket "]"))"#
  );
}
