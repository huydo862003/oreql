use super::*;

#[test]
fn base__create_trigger__with_after_insert__should_parse() {
  assert_tree!(
    "CREATE TRIGGER trg AFTER INSERT ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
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
