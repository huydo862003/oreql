use super::*;

/// Snowflake IFF(condition, true_val, false_val) - 3-arg conditional expression
#[test]
fn snowflake__expr__iff_conditional__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "IFF(a > b, a, b)",
    r#"(CallExpression
  (Identifier "IFF")
  (LParen "(")
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (Whitespace " ")
    (Identifier "b"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
