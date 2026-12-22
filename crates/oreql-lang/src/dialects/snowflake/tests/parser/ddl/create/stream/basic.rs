use super::*;

/// Snowflake `CREATE STREAM my_stream`: basic stream creation
#[test]
fn snowflake__ddl__create_stream__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE STREAM my_stream",
    r#"(CreateStreamStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordStream "STREAM")
  (Whitespace " ")
  (Identifier "my_stream"))"#
  );
}

/// Snowflake `DEFINE STREAM s ON TABLE t` DCM declarative form
#[test]
fn snowflake__define_stream__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "DEFINE STREAM s ON TABLE t",
    r#"(CreateStreamStatement
  (KeywordDefine "DEFINE")
  (Whitespace " ")
  (KeywordStream "STREAM")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
