use super::*;

/// CREATE TRIGGER with BEFORE INSERT and FOR EACH ROW
#[test]
fn mysql__create_trigger__basic() {
  assert_tree!(
    MysqlDialect,
    "CREATE TRIGGER trg BEFORE INSERT ON t FOR EACH ROW BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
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
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
