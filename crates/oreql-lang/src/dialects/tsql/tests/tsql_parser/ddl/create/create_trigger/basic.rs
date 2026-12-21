use super::*;

#[test]
fn tsql__create_trigger__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TRIGGER trg_t ON t AFTER INSERT AS BEGIN SELECT 1 END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg_t")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAfter "AFTER")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
