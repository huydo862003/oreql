use super::*;

/// CREATE TRIGGER with WHEN condition filters trigger execution
#[test]
#[ignore]
fn when_clause_produces_error() {
  assert_tree!(
    SqliteDialect,
    "CREATE TRIGGER tr BEFORE INSERT ON t WHEN NEW.a > 0 BEGIN SELECT 1; END",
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
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (DotExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "NEW"))
        (Dot ".")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
