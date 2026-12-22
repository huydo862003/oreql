use super::*;

/// Snowflake `CREATE TASK my_task WAREHOUSE = my_wh SCHEDULE = 'USING CRON 0 9 * * * UTC' AS SELECT 1`
#[test]
fn snowflake__ddl__create_task__warehouse_cron_schedule__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TASK my_task WAREHOUSE = my_wh SCHEDULE = 'USING CRON 0 9 * * * UTC' AS SELECT 1",
    r#"(CreateTaskStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (Whitespace " ")
  (Identifier "my_task")
  (Whitespace " ")
  (KeywordWarehouse "WAREHOUSE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "my_wh")
  (Whitespace " ")
  (KeywordSchedule "SCHEDULE")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'USING CRON 0 9 * * * UTC'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Snowflake `CREATE TASK t WAREHOUSE = wh SCHEDULE = '5 MINUTES' AS SELECT 1`
#[test]
fn snowflake__ddl__create_task__warehouse_schedule__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TASK t WAREHOUSE = wh SCHEDULE = '5 MINUTES' AS SELECT 1",
    r#"(CreateTaskStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordWarehouse "WAREHOUSE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "wh")
  (Whitespace " ")
  (KeywordSchedule "SCHEDULE")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'5 MINUTES'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Snowflake `CREATE OR REPLACE TASK t USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE = 'XSMALL' SCHEDULE = 'USING CRON * * * * * UTC' AS SELECT 1`
#[test]
fn snowflake__ddl__create_task__or_replace_serverless__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE OR REPLACE TASK t USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE = 'XSMALL' SCHEDULE = 'USING CRON * * * * * UTC' AS SELECT 1",
    r#"(CreateTaskStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (Identifier "USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'XSMALL'"))
  (Whitespace " ")
  (KeywordSchedule "SCHEDULE")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'USING CRON * * * * * UTC'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Snowflake `CREATE TASK t AFTER parent_task WHEN SYSTEM$STREAM_HAS_DATA('s') AS SELECT 1`
#[test]
fn snowflake__ddl__create_task__after_when__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TASK t AFTER parent_task WHEN SYSTEM$STREAM_HAS_DATA('s') AS SELECT 1",
    r#"(CreateTaskStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (Identifier "AFTER")
  (Whitespace " ")
  (Identifier "parent_task")
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (CallExpression
    (Whitespace " ")
    (Identifier "SYSTEM$STREAM_HAS_DATA")
    (LParen "(")
    (StringLiteral
      (String "'s'"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Snowflake `CREATE TASK t CLONE src`
#[test]
fn snowflake__ddl__create_task__clone__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TASK t CLONE src",
    r#"(CreateTaskStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordClone "CLONE")
  (Whitespace " ")
  (Identifier "src"))"#
  );
}

/// Snowflake `CREATE TASK IF NOT EXISTS t WAREHOUSE = wh AS SELECT 1`
#[test]
fn snowflake__ddl__create_task__if_not_exists__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TASK IF NOT EXISTS t WAREHOUSE = wh AS SELECT 1",
    r#"(CreateTaskStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordWarehouse "WAREHOUSE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "wh")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Snowflake `CREATE TASK t EXECUTE AS USER alice AS sql`
#[test]
fn snowflake__ddl__create_task__execute_as_user__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TASK t EXECUTE AS USER alice AS SELECT 1",
    r#"(CreateTaskStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Snowflake `DEFINE TASK t STARTED AS sql` DCM declarative form
#[test]
fn snowflake__define_task__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "DEFINE TASK t STARTED AS SELECT 1",
    r#"(CreateTaskStatement
  (KeywordDefine "DEFINE")
  (Whitespace " ")
  (KeywordTask "TASK")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (Identifier "STARTED")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
