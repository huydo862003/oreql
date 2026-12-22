use super::*;

/// Trino `DATE_DIFF('day', d1, d2)` function for date arithmetic
#[test]
fn trino__expr__date_diff__should_parse() {
  assert_expression!(
    TrinoDialect,
    "DATE_DIFF('day', d1, d2)",
    r#"(CallExpression
  (Identifier "DATE_DIFF")
  (LParen "(")
  (StringLiteral
    (String "'day'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "d1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "d2")
  (RParen ")"))"#
  );
}
