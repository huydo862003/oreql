use super::*;

/// Snowflake `{*}`: all columns as object constructor
#[test]
fn snowflake__expr__object_construct_star__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "{*}",
    r#"(ObjectConstructExpression
  (LBrace "{")
  (StarExpression
    (Star "*"))
  (RBrace "}"))"#
  );
}

/// Snowflake `{* ILIKE 'pat'}`: columns matching pattern as object
#[test]
fn snowflake__expr__object_construct_star_ilike__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "{* ILIKE 'col%'}",
    r#"(ObjectConstructExpression
  (LBrace "{")
  (IlikeExpression
    (StarExpression
      (Star "*"))
    (Whitespace " ")
    (KeywordIlike "ILIKE")
    (StringLiteral
      (Whitespace " ")
      (String "'col%'")))
  (RBrace "}"))"#
  );
}

/// Snowflake `{* EXCLUDE (col1, col2)}`: all columns except listed as object
#[test]
fn snowflake__expr__object_construct_star_exclude__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "{* EXCLUDE (a, b)}",
    r#"(ObjectConstructExpression
  (LBrace "{")
  (SelectExceptClause
    (StarExpression
      (Star "*"))
    (Whitespace " ")
    (KeywordExclude "EXCLUDE")
    (SelectExceptColumnList
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")")))
  (RBrace "}"))"#
  );
}

/// Snowflake `{'key': val, ...}`: explicit key/value object constructor
#[test]
fn snowflake__expr__object_construct_kv__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "{'k': 1}",
    r#"(ObjectConstructExpression
  (LBrace "{")
  (StringLiteral
    (String "'k'"))
  (Colon ":")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RBrace "}"))"#
  );
}
