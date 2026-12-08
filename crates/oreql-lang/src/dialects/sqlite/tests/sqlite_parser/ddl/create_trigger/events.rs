use super::*;

/// CREATE TRIGGER with AFTER DELETE event
#[test]
fn after_delete() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr AFTER DELETE ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (Whitespace " ")
  (KeywordAfter "AFTER")
  (Whitespace " ")
  (KeywordDelete "DELETE")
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

/* before update */

/// CREATE TRIGGER with BEFORE UPDATE event
#[test]
fn before_update() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr BEFORE UPDATE ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (Whitespace " ")
  (KeywordBefore "BEFORE")
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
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

/* before delete */

/// CREATE TRIGGER with BEFORE DELETE event
#[test]
fn before_delete() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr BEFORE DELETE ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (Whitespace " ")
  (KeywordBefore "BEFORE")
  (Whitespace " ")
  (KeywordDelete "DELETE")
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

/* after update */

/// CREATE TRIGGER with AFTER UPDATE event
#[test]
fn after_update() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr AFTER UPDATE ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (Whitespace " ")
  (KeywordAfter "AFTER")
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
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

/* update of columns */

/// CREATE TRIGGER with AFTER UPDATE OF specific columns
#[test]
fn after_update_of_columns() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr AFTER UPDATE OF a, b ON t BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
  (Whitespace " ")
  (KeywordAfter "AFTER")
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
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
