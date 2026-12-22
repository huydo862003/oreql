use super::*;

/// Snowflake `CREATE STAGE my_stage`
#[test]
fn snowflake__ddl__create_stage__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE STAGE my_stage",
    r#"(CreateStageStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordStage "STAGE")
  (Whitespace " ")
  (Identifier "my_stage"))"#
  );
}
