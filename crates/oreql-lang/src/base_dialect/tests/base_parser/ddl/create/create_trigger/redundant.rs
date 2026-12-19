use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__create_trigger__redundant_before_on__should_recover_on() {
  assert_tree!(
    "CREATE TRIGGER tr BEFORE INSERT FOO ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO"))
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
  (KeywordEnd "END"))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
