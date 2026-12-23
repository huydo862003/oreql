use super::*;

/// PIVOT: rotate rows into columns (SQL:2003 T611, SQL Server / Oracle form)
#[test]
fn base__select__pivot__should_parse() {
  assert_tree!(
    "SELECT * FROM sales PIVOT (SUM(amount) FOR quarter IN (Q1, Q2)) AS p",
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
      (TableAliasExpression
        (PivotExpression
          (Whitespace " ")
          (Identifier "sales")
          (PivotClause
            (Whitespace " ")
            (KeywordPivot "PIVOT")
            (Whitespace " ")
            (LParen "(")
            (CallExpression
              (Identifier "SUM")
              (LParen "(")
              (Identifier "amount")
              (RParen ")"))
            (Whitespace " ")
            (KeywordFor "FOR")
            (InExpression
              (Whitespace " ")
              (Identifier "quarter")
              (Whitespace " ")
              (KeywordIn "IN")
              (Whitespace " ")
              (LParen "(")
              (Identifier "Q1")
              (Comma ",")
              (Whitespace " ")
              (Identifier "Q2")
              (RParen ")"))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "p")))))"#
  );
}
