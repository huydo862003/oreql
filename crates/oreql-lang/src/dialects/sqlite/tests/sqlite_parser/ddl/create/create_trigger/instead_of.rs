use super::*;

#[test]
fn sqlite__create_trigger__instead_of_insert__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr_instead INSTEAD OF INSERT ON v_t BEGIN INSERT INTO t VALUES (NEW.id); END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr_instead")
  (TriggerTiming
    (Whitespace " ")
    (KeywordInstead "INSTEAD")
    (Whitespace " ")
    (KeywordOf "OF"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "v_t"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordValues "VALUES")
  (Whitespace " ")
  (LParen "(")
  (Identifier "NEW")
  (Dot ".")
  (Identifier "id")
  (RParen ")")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
