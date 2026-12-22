use super::*;
/// Snowflake `$1` positional column reference used in stage file queries
#[test]
fn snowflake__expr__dollar_positional__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "$1",
    r#"(PlaceholderExpression
  (SessionParameter "$1"))"#
  );
}

/// Snowflake qualified positional reference: alias.$1 selects first column of alias
#[test]
fn snowflake__expr__qualified_positional_reference__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "t.$1",
    r#"(DotExpression
  (Identifier "t")
  (Dot ".")
  (SessionParameter "$1"))"#
  );
}
