use super::*;

/// Snowflake `CREATE PIPE my_pipe`
#[test]
fn snowflake__ddl__create_pipe__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE PIPE my_pipe",
    r#"(CreatePipeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPipe "PIPE")
  (Whitespace " ")
  (Identifier "my_pipe"))"#
  );
}
