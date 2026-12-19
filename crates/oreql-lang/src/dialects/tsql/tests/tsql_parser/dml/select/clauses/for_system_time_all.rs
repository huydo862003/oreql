use super::*;

#[test]
fn tsql__select__for_system_time_all__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR SYSTEM_TIME ALL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (TableReference
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordFor "FOR")
        (Whitespace " ")
        (KeywordSystemTime "SYSTEM_TIME")
        (Whitespace " ")
        (KeywordAll "ALL")))))"#
  );
}

#[test]
fn tsql__select__for_system_time_contained_in__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR SYSTEM_TIME CONTAINED IN ('2026-01-01', '2026-12-31')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (TableReference
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordFor "FOR")
        (Whitespace " ")
        (KeywordSystemTime "SYSTEM_TIME")
        (Whitespace " ")
        (Identifier "CONTAINED")
        (Whitespace " ")
        (KeywordIn "IN")
        (Whitespace " ")
        (LParen "(")
        (StringLiteral
          (String "'2026-01-01'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'2026-12-31'"))
        (RParen ")")))))"#
  );
}
