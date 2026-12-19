use super::*;

#[test]
fn mysql__create_event__on_schedule_every__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE EVENT ev_cleanup ON SCHEDULE EVERY 1 DAY DO DELETE FROM logs",
    r#"(CreateEventStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (TableReference
    (Whitespace " ")
    (Identifier "ev_cleanup"))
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
        (TableReference
          (Whitespace " ")
          (Identifier "logs"))))))"#
  );
}
