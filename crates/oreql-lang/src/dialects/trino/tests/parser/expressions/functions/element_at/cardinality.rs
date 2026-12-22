use super::*;

/// Trino `CARDINALITY(arr)` function to get array size
#[test]
fn trino__expr__cardinality__should_parse() {
  assert_expression!(
    TrinoDialect,
    "CARDINALITY(arr)",
    r#"(CallExpression
  (Identifier "CARDINALITY")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}
