use super::*;

#[test]
fn mysql__start_transaction__should_parse() {
  assert_tree!(
    MysqlDialect,
    "START TRANSACTION",
    r#"(BeginStatement
  (KeywordStart "START")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn mysql__commit__should_parse() {
  assert_tree!(
    MysqlDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

#[test]
fn mysql__rollback__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

#[test]
fn mysql__savepoint__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

#[test]
fn mysql__rollback_to_savepoint__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ROLLBACK TO SAVEPOINT sp1",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (RollbackToClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordSavepoint "SAVEPOINT")
    (Whitespace " ")
    (Identifier "sp1")))"#
  );
}

#[test]
fn mysql__release_savepoint__should_parse() {
  assert_tree!(
    MysqlDialect,
    "RELEASE SAVEPOINT sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

/// MySQL `RESET MASTER`: reset binary log
#[test]
fn mysql__reset_master__should_parse() {
  assert_tree!(
    MysqlDialect,
    "RESET MASTER",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (KeywordMaster "MASTER"))"#
  );
}

/// MySQL `RESET SLAVE`: reset replication slave state
#[test]
fn mysql__reset_slave__should_parse() {
  assert_tree!(
    MysqlDialect,
    "RESET SLAVE",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (KeywordSlave "SLAVE"))"#
  );
}

#[test]
fn mysql__show_engine_innodb_status__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW ENGINE InnoDB STATUS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordEngine "ENGINE")
  (Whitespace " ")
  (Identifier "InnoDB")
  (Whitespace " ")
  (KeywordStatus "STATUS"))"#
  );
}

#[test]
fn mysql__create_event__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE EVENT my_event ON SCHEDULE EVERY 1 DAY DO SELECT 1",
    r#"(CreateEventStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (Identifier "my_event")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchedule "SCHEDULE")
  (Whitespace " ")
  (KeywordEvery "EVERY")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (Identifier "DAY")
  (Whitespace " ")
  (KeywordDo "DO")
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

/// MySQL `DROP EVENT IF EXISTS my_event`: drop an event with guard clause
#[test]
fn mysql__drop_event_if_exists__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP EVENT IF EXISTS my_event",
    r#"(DropEventStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "my_event"))"#
  );
}

#[test]
fn mysql__call__multiple_args__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CALL my_proc(1, 2, 3)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}
