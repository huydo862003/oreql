use super::*;

#[test]
fn tsql__commands__create_event_session__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EVENT SESSION xe_slow ON SERVER ADD EVENT sqlserver.sql_statement_completed",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "xe_slow")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (TableReference
    (Whitespace " ")
    (Identifier "sqlserver")
    (Dot ".")
    (Identifier "sql_statement_completed")))"#
  );
}
