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

#[test]
fn base__select__pivot_other__should_parse() {
  assert_tree!(
    "SELECT * FROM sales PIVOT (SUM(amount) FOR quarter IN ('Q1', 'Q2', 'Q3', 'Q4'))",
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
            (StringLiteral
              (String "'Q1'"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'Q2'"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'Q3'"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'Q4'"))
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

#[test]
fn base__select__pivot_avg__should_parse() {
  assert_tree!(
    "SELECT * FROM scores PIVOT (AVG(score) FOR subject IN ('Math', 'Science'))",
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
      (PivotExpression
        (Whitespace " ")
        (Identifier "scores")
        (PivotClause
          (Whitespace " ")
          (KeywordPivot "PIVOT")
          (Whitespace " ")
          (LParen "(")
          (CallExpression
            (Identifier "AVG")
            (LParen "(")
            (Identifier "score")
            (RParen ")"))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "subject")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (StringLiteral
              (String "'Math'"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'Science'"))
            (RParen ")"))
          (RParen ")"))))))"#
  );
}
