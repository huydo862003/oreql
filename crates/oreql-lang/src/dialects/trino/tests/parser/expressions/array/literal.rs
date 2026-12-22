use super::*;

/// Trino ARRAY[1, 2, 3] constructor with square brackets
#[test]
fn trino__expr__array__literal__should_parse() {
  assert_expression!(
    TrinoDialect,
    "ARRAY[1, 2, 3]",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RBracket "]"))"#
  );
}
