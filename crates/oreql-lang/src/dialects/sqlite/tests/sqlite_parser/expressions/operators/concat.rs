use super::*;

/* string concatenation */

/// String concatenation with double pipe operator
#[test]
fn sqlite__concat__with_string_concatenation__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x || y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}
