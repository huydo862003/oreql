use super::*;

/// CREATE TRIGGER with EXECUTE FUNCTION body - Postgres style
#[test]
fn base__create_trigger__execute_function__should_parse() {
  assert_tree!(
    "CREATE TRIGGER trg BEFORE UPDATE ON t FOR EACH ROW EXECUTE FUNCTION audit_log()",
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
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordRow "ROW"))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "audit_log")
    (LParen "(")
    (RParen ")")))"#
  );
}

#[test]
fn base__create_trigger__other__should_parse() {
  assert_tree!(
    "CREATE TRIGGER tr_delete BEFORE DELETE ON orders FOR EACH ROW EXECUTE FUNCTION audit_delete()",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr_delete")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordDelete "DELETE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "orders")
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordRow "ROW"))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "audit_delete")
    (LParen "(")
    (RParen ")")))"#
  );
}

#[test]
fn base__create_trigger__after_update__should_parse() {
  assert_tree!(
    "CREATE TRIGGER tr_update AFTER UPDATE ON employees FOR EACH ROW EXECUTE FUNCTION log_update()",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr_update")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "employees")
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordRow "ROW"))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "log_update")
    (LParen "(")
    (RParen ")")))"#
  );
}
