use super::*;

#[test]
fn mysql__create_event__at_timestamp__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE EVENT ev1 ON SCHEDULE AT '2025-01-01 00:00:00' DO DELETE FROM logs",
    r#"(CreateEventStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (Identifier "ev1")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchedule "SCHEDULE")
  (Whitespace " ")
  (KeywordAt "AT")
  (StringLiteral
    (Whitespace " ")
    (String "'2025-01-01 00:00:00'"))
  (Whitespace " ")
  (KeywordDo "DO")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "logs")))))"#
  );
}

#[test]
fn mysql__create_event__if_not_exists__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE EVENT IF NOT EXISTS ev2 ON SCHEDULE EVERY 1 HOUR DO DELETE FROM logs",
    r#"(CreateEventStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "ev2")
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
  (Identifier "HOUR")
  (Whitespace " ")
  (KeywordDo "DO")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "logs")))))"#
  );
}

#[test]
fn mysql__create_event__on_schedule_every__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE EVENT ev_cleanup ON SCHEDULE EVERY 1 DAY DO DELETE FROM logs",
    r#"(CreateEventStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (Identifier "ev_cleanup")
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
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "logs")))))"#
  );
}
