use super::*;

#[test]
fn mysql__create_trigger__set_single_statement_body__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TRIGGER tr_audit BEFORE UPDATE ON users FOR EACH ROW SET NEW.updated_at = NOW()",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr_audit")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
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
      (Identifier "updated_at"))
    (Whitespace " ")
    (Eq "=")
    (CallExpression
      (Whitespace " ")
      (Identifier "NOW")
      (LParen "(")
      (RParen ")"))))"#
  );
}
