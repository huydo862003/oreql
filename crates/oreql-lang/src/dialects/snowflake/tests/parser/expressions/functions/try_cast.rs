use super::*;

/// Snowflake TRY_CAST returns NULL on failure instead of error
#[test]
fn snowflake__expr__functions__try_cast__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "TRY_CAST(x AS INTEGER)",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}
