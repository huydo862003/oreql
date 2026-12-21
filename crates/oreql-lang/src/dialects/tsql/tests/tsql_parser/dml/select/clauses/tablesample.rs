use super::*;

#[test]
fn tsql__select__tablesample_percent_repeatable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM dbo.t TABLESAMPLE (10 PERCENT) REPEATABLE (123)",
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
      (TableSampleExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "t"))
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (Whitespace " ")
          (KeywordPercent "PERCENT")
          (RParen ")")
          (Whitespace " ")
          (KeywordRepeatable "REPEATABLE")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "123"))
          (RParen ")"))))))"#
  );
}
