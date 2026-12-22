use super::*;

/// Trino ROW(...) constructor
#[test]
fn trino__expr__row__constructor__should_parse() {
  assert_expression!(
    TrinoDialect,
    "ROW(1, 'alice')",
    r#"(RowExpression
  (KeywordRow "ROW")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'alice'"))
  (RParen ")"))"#
  );
}
