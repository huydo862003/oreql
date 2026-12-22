use super::*;

/// Spark `SIZE(arr)` function to get array length
#[test]
fn spark__expr__size__should_parse() {
  assert_expression!(
    SparkDialect,
    "SIZE(arr)",
    r#"(CallExpression
  (Identifier "SIZE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}
