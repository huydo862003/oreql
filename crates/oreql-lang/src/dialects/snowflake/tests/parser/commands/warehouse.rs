use super::*;

/// Snowflake `ALTER WAREHOUSE wh SUSPEND`: suspend a running warehouse
#[test]
fn snowflake__alter_warehouse__suspend__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER WAREHOUSE wh SUSPEND",
    r#"(AlterWarehouseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordWarehouse "WAREHOUSE")
  (Whitespace " ")
  (Identifier "wh")
  (Whitespace " ")
  (KeywordSuspend "SUSPEND"))"#
  );
}

/// Snowflake `CREATE ALERT my_alert ON SCHEDULE 1 MINUTE IF (EXISTS (...)) THEN CALL notify()`
#[test]
fn snowflake__create_alert__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE ALERT my_alert ON SCHEDULE 1 MINUTE IF (EXISTS (SELECT 1 FROM t WHERE val > 100)) THEN CALL notify()",
    r#"(CreateAlertStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAlert "ALERT")
  (Whitespace " ")
  (Identifier "my_alert")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchedule "SCHEDULE")
  (Whitespace " ")
  (Number "1")
  (Whitespace " ")
  (Identifier "MINUTE")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (LParen "(")
  (ExistsExpression
    (KeywordExists "EXISTS")
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "val")
    (Whitespace " ")
    (Gt ">")
    (Whitespace " ")
    (Number "100")
    (RParen ")"))
  (RParen ")")
  (Whitespace " ")
  (KeywordThen "THEN")
  (CallStatement
    (Whitespace " ")
    (KeywordCall "CALL")
    (Whitespace " ")
    (Identifier "notify")
    (LParen "(")
    (RParen ")")))"#
  );
}

/// Snowflake `EXECUTE IMMEDIATE 'SELECT 1'`: execute a SQL string dynamically
#[test]
fn snowflake__execute_immediate__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "EXECUTE IMMEDIATE 'SELECT 1'",
    r#"(ExecuteImmediateStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT 1'")))"#
  );
}

/// Snowflake `USE mydb`: switch active database
#[test]
fn snowflake__commands__use__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
