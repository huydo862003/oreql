use super::*;

/// Snowflake `ALTER WAREHOUSE wh RESUME`: resume a suspended warehouse
#[test]
fn snowflake__alter_warehouse__resume__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER WAREHOUSE wh RESUME",
    r#"(AlterWarehouseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordWarehouse "WAREHOUSE")
  (Whitespace " ")
  (Identifier "wh")
  (Whitespace " ")
  (KeywordResume "RESUME"))"#
  );
}

/// Snowflake `CREATE STAGE my_stage URL = 's3://bucket/'`
#[test]
fn snowflake__create_stage__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE STAGE my_stage URL = 's3://bucket/'",
    r#"(CreateStageStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordStage "STAGE")
  (Whitespace " ")
  (Identifier "my_stage")
  (Whitespace " ")
  (Identifier "URL")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (String "'s3://bucket/'"))"#
  );
}

/// Snowflake `LIST @my_stage`
#[test]
fn snowflake__list_stage__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "LIST @my_stage",
    r#"(ListStatement
  (KeywordList "LIST")
  (Whitespace " ")
  (At "@")
  (Identifier "my_stage"))"#
  );
}

/// Snowflake `SHOW WAREHOUSES` lists warehouse objects
#[test]
fn snowflake__show_warehouses__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SHOW WAREHOUSES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "WAREHOUSES"))"#
  );
}

/// Snowflake `SHOW STAGES` lists stage objects
#[test]
fn snowflake__show_stages__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SHOW STAGES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "STAGES"))"#
  );
}

/// Snowflake `USE WAREHOUSE my_wh`: switch active warehouse
#[test]
fn snowflake__use_warehouse__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "USE WAREHOUSE my_wh",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (KeywordWarehouse "WAREHOUSE")
  (Whitespace " ")
  (Identifier "my_wh"))"#
  );
}

/// Snowflake `USE DATABASE mydb`: switch active database
#[test]
fn snowflake__use_database__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "USE DATABASE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// Snowflake `CREATE PIPE my_pipe AS COPY INTO t FROM @stage`
#[test]
fn snowflake__create_pipe__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE PIPE my_pipe AS COPY INTO t FROM @stage",
    r#"(CreatePipeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPipe "PIPE")
  (Whitespace " ")
  (Identifier "my_pipe")
  (Whitespace " ")
  (KeywordAs "AS")
  (CopyStatement
    (Whitespace " ")
    (KeywordCopy "COPY")
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (CopyDirectionClause
      (Whitespace " ")
      (KeywordFrom "FROM")))
  (ErrorNode
    (Whitespace " ")
    (At "@")
    (KeywordStage "stage")))"#
  );
}

/// Snowflake `CREATE STREAM my_stream ON TABLE t` creates a change-tracking stream
#[test]
fn snowflake__create_stream__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE STREAM my_stream ON TABLE t",
    r#"(CreateStreamStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordStream "STREAM")
  (Whitespace " ")
  (Identifier "my_stream")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
