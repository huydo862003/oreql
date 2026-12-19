use super::*;

#[test]
fn oracle__create_trigger__for_each_row__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TRIGGER trg_emp AFTER UPDATE ON emp FOR EACH ROW BEGIN NULL; END;",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg_emp")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordRow "ROW"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordNull "NULL")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
