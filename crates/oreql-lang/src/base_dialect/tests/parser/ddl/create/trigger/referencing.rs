use super::*;

/// CREATE TRIGGER with REFERENCING OLD ROW - ISO SQL F111 transition variable
#[test]
fn base__create_trigger__referencing_old_row__should_parse() {
  assert_tree!(
    "CREATE TRIGGER trg AFTER UPDATE ON t REFERENCING OLD ROW AS old_row FOR EACH ROW BEGIN SELECT 1; END",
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
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TriggerReferencingClause
    (Whitespace " ")
    (KeywordReferencing "REFERENCING")
    (Whitespace " ")
    (Identifier "OLD")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "old_row"))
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

/// CREATE TRIGGER with REFERENCING OLD TABLE NEW TABLE - ISO SQL F111 statement-level
#[test]
fn base__create_trigger__referencing_old_new_table__should_parse() {
  assert_tree!(
    "CREATE TRIGGER trg AFTER UPDATE ON t REFERENCING OLD TABLE AS old_tbl NEW TABLE AS new_tbl FOR EACH STATEMENT BEGIN SELECT 1; END",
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
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TriggerReferencingClause
    (Whitespace " ")
    (KeywordReferencing "REFERENCING")
    (Whitespace " ")
    (Identifier "OLD")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "old_tbl")
    (Whitespace " ")
    (Identifier "NEW")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "new_tbl"))
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordStatement "STATEMENT"))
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

#[test]
fn base__create_trigger__referencing_other__should_parse() {
  assert_tree!(
    "CREATE TRIGGER tr_audit AFTER UPDATE ON t REFERENCING NEW TABLE AS new_t FOR EACH STATEMENT EXECUTE FUNCTION audit()",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr_audit")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TriggerReferencingClause
    (Whitespace " ")
    (KeywordReferencing "REFERENCING")
    (Whitespace " ")
    (Identifier "NEW")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "new_t"))
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordStatement "STATEMENT"))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "audit")
    (LParen "(")
    (RParen ")")))"#
  );
}
