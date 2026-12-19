use super::*;

/// CREATE TRIGGER with INSERT body statement
#[test]
fn sqlite__create_trigger_statement__with_insert_body__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER log_insert AFTER INSERT ON users BEGIN INSERT INTO audit_log (user_id) VALUES (NEW.id) END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "log_insert")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "audit_log")
  (Whitespace " ")
  (LParen "(")
  (Identifier "user_id")
  (RParen ")")
  (Whitespace " ")
  (KeywordValues "VALUES")
  (Whitespace " ")
  (LParen "(")
  (Identifier "NEW")
  (Dot ".")
  (Identifier "id")
  (RParen ")")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// CREATE TRIGGER with UPDATE body statement and WHEN clause
#[test]
fn sqlite__create_trigger_statement__with_update_body_and_when_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER check_balance BEFORE UPDATE OF balance ON accounts WHEN NEW.balance < 0 BEGIN UPDATE accounts SET balance = 0 WHERE id = NEW.id END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "check_balance")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "balance"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "accounts"))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "NEW")
        (Dot ".")
        (Identifier "balance"))
      (Operator
        (Whitespace " ")
        (Lt "<"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (Identifier "accounts")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "balance")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "0")
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (Whitespace " ")
  (Identifier "id")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "NEW")
  (Dot ".")
  (Identifier "id")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
