use super::*;

#[test]
fn tsql__create_trigger__instead_of_insert__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TRIGGER dbo.tr_instead ON dbo.v_t INSTEAD OF INSERT AS BEGIN INSERT INTO dbo.t (id) SELECT id FROM inserted; END",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "dbo")
  (Dot ".")
  (Identifier "tr_instead")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "v_t"))
  (Whitespace " ")
  (KeywordInstead "INSTEAD")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (InsertStatement
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (DotExpression
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "t"))
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "id")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "inserted")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
