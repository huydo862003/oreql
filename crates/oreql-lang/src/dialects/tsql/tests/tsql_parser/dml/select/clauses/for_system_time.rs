use super::*;

#[test]
fn tsql__select__for_system_time_as_of__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM dbo.t FOR SYSTEM_TIME AS OF '2026-01-01'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordFor "FOR")
        (Whitespace " ")
        (KeywordSystemTime "SYSTEM_TIME")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordOf "OF")
        (StringLiteral
          (Whitespace " ")
          (String "'2026-01-01'"))))))"#
  );
}

#[test]
fn tsql__select__for_system_time_between__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM dbo.t FOR SYSTEM_TIME BETWEEN '2026-01-01' AND '2026-02-01'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordFor "FOR")
        (Whitespace " ")
        (KeywordSystemTime "SYSTEM_TIME")
        (Whitespace " ")
        (KeywordBetween "BETWEEN")
        (BinaryExpression
          (StringLiteral
            (Whitespace " ")
            (String "'2026-01-01'"))
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (StringLiteral
            (Whitespace " ")
            (String "'2026-02-01'")))))))"#
  );
}
