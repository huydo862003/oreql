use super::*;

#[test]
fn duckdb__expr__comparison__eq__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
fn duckdb__expr__comparison__neq__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
fn duckdb__expr__comparison__lt_gt__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a < b AND c > d",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Lt "<"))
    (Whitespace " ")
    (Identifier "b"))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "c")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (Whitespace " ")
    (Identifier "d")))"#
  );
}
