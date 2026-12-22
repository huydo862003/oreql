use super::*;

/// CREATE TRIGGER with OR trigger event: multiple events
#[test]
fn base__create_trigger__or_events__should_parse() {
  assert_tree!(
    "CREATE TRIGGER trg AFTER INSERT OR UPDATE OR DELETE ON t BEGIN SELECT 1; END",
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
  (KeywordOr "OR")
  (TriggerEvent
    (Whitespace " ")
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOr "OR")
  (TriggerEvent
    (Whitespace " ")
    (KeywordDelete "DELETE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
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

/// CREATE TRIGGER with WHEN condition - ISO SQL trigger filter predicate
#[test]
fn base__create_trigger__when_condition__should_parse() {
  assert_tree!(
    "CREATE TRIGGER trg AFTER INSERT ON t FOR EACH ROW WHEN (NEW.salary > 1000) EXECUTE FUNCTION f()",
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
  (Whitespace " ")
  (Identifier "t")
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordRow "ROW"))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (DotExpression
          (Identifier "NEW")
          (Dot ".")
          (Identifier "salary"))
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1000")))
      (RParen ")")))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "f")
    (LParen "(")
    (RParen ")")))"#
  );
}
