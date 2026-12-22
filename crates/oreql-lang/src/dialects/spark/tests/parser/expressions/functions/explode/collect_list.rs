use super::*;

/// Spark `COLLECT_LIST(col)` aggregate to collect values into a list
#[test]
fn spark__expr__collect_list__should_parse() {
  assert_expression!(
    SparkDialect,
    "COLLECT_LIST(col)",
    r#"(CallExpression
  (Identifier "COLLECT_LIST")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
