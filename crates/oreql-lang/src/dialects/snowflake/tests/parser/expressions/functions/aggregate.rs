use super::*;

/// Snowflake COUNT(DISTINCT col): distinct aggregate
#[test]
fn snowflake__expr__functions__count_distinct__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake SUM(DISTINCT amount): distinct sum
#[test]
fn snowflake__expr__functions__sum_distinct__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "SUM(DISTINCT amount)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "amount")
  (RParen ")"))"#
  );
}
