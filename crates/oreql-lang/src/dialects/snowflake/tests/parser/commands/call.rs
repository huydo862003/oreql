use super::*;

/// Snowflake CALL statement for invoking stored procedures
#[test]
fn snowflake__call__procedure__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CALL my_proc(1, 'a')",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (RParen ")"))"#
  );
}
