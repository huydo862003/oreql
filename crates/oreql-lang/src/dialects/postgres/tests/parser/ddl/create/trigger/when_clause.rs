use super::*;

/// CREATE TRIGGER with WHEN (condition) clause - Postgres wraps the condition in parens
#[test]
fn postgres__create_trigger__when_clause__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TRIGGER tr AFTER INSERT ON t FOR EACH ROW WHEN (NEW.a > 0) BEGIN SELECT 1; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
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
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (DotExpression
        (Identifier "NEW")
        (Dot ".")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (RParen ")"))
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
fn postgres__create_trigger__when_clause_delete__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TRIGGER tr BEFORE DELETE ON t FOR EACH ROW WHEN (OLD.active = true) EXECUTE FUNCTION my_fn()",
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
    (KeywordDelete "DELETE"))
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
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (DotExpression
        (Identifier "OLD")
        (Dot ".")
        (Identifier "active"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))
    (RParen ")"))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "my_fn")
    (LParen "(")
    (RParen ")")))"#
  );
}

#[test]
fn postgres__create_trigger__when_clause_update__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TRIGGER tr AFTER UPDATE ON t FOR EACH ROW WHEN (NEW.a IS NOT NULL) EXECUTE FUNCTION my_fn()",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr")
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
    (Whitespace " ")
    (LParen "(")
    (IsExpression
      (DotExpression
        (Identifier "NEW")
        (Dot ".")
        (Identifier "a"))
      (Whitespace " ")
      (KeywordIs "IS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))
    (RParen ")"))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "my_fn")
    (LParen "(")
    (RParen ")")))"#
  );
}
