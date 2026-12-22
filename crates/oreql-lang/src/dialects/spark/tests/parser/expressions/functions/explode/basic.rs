use super::*;

/// Spark `EXPLODE(arr)` function to expand arrays into rows
#[test]
fn spark__expr__explode__should_parse() {
  assert_expression!(
    SparkDialect,
    "EXPLODE(arr)",
    r#"(CallExpression
  (Identifier "EXPLODE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}
