use super::*;

#[test]
fn tsql__commands__create_event_session_with_target__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EVENT SESSION xe1 ON SERVER ADD EVENT sqlserver.rpc_completed ADD TARGET package0.ring_buffer",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "xe1")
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
    (Identifier "rpc_completed"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordTarget "TARGET")
  (TableReference
    (Whitespace " ")
    (Identifier "package0")
    (Dot ".")
    (Identifier "ring_buffer")))"#
  );
}
