use super::*;

/// Snowflake $variable references bind to named session variables
#[test]
fn snowflake__expr__dollar_variable__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "$my_var",
    r#"(PlaceholderExpression
  (SessionParameter "$my_var"))"#
  );
}
