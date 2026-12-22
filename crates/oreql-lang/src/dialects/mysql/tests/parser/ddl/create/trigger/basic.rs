use super::*;

/// MySQL CREATE TRIGGER BEFORE INSERT FOR EACH ROW with SET body
#[test]
fn mysql__ddl__create_trigger_before_insert__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TRIGGER trig BEFORE INSERT ON t FOR EACH ROW SET NEW.created = NOW()",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trig")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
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
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (DotExpression
      (Whitespace " ")
      (Identifier "NEW")
      (Dot ".")
      (Identifier "created"))
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "NOW")
      (LParen "(")
      (RParen ")"))))"#
  );
}
