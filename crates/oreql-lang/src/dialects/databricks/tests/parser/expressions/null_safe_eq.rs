use super::*;

/// Databricks <=> NULL-safe equality operator
#[test]
fn databricks__expr__null_safe_eq__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "a <=> b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (NullSafeEq "<=>"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
