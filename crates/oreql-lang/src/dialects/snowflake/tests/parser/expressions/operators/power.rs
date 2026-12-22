use super::*;

#[test]
fn snowflake__expr__operators__power__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "2 ** 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "2"))
  (Operator
    (Whitespace " ")
    (DStar "**"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}
