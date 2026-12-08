use super::*;

/// CREATE TEMP TRIGGER for temporary trigger creation
#[test]
fn temp_trigger() {
  assert_tree!(
    SqliteDialect,
    "CREATE TEMP TRIGGER tr BEFORE INSERT ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (Whitespace " ")
  (KeywordBefore "BEFORE")
  (Whitespace " ")
  (KeywordInsert "INSERT")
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
