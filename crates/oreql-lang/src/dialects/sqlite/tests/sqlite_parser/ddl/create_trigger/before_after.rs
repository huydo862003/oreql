use super::*;

/// CREATE TRIGGER with BEFORE INSERT timing
#[test]
fn before_insert() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr BEFORE INSERT ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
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

/* instead of */

/// CREATE TRIGGER with INSTEAD OF INSERT timing
#[test]
fn instead_of_insert() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr INSTEAD OF INSERT ON v BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (Whitespace " ")
  (KeywordInstead "INSTEAD")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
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
