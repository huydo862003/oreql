use super::*;

#[test]
fn oracle__create_trigger__when_clause__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TRIGGER trg_emp BEFORE INSERT ON emp FOR EACH ROW WHEN (NEW.sal > 0) BEGIN NULL; END;",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg_emp")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordRow "ROW"))
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (DotExpression
        (Identifier "NEW")
        (Dot ".")
        (Identifier "sal"))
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
  (KeywordNull "NULL")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
