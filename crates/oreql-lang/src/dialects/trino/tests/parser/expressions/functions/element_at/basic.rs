use super::*;

/// Trino `ELEMENT_AT(arr, idx)` returns element at index
#[test]
fn trino__expr__element_at__should_parse() {
  assert_expression!(
    TrinoDialect,
    "ELEMENT_AT(arr, 1)",
    r#"(CallExpression
  (Identifier "ELEMENT_AT")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
