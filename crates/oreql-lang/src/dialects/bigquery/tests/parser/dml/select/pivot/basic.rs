use super::*;

/// BigQuery PIVOT in FROM clause with column aliases
#[test]
fn bigquery__select__pivot_with_aliases__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM t PIVOT (SUM(val) FOR col IN ('a' AS alias_a, 'b' AS alias_b))",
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
        (Identifier "t")
        (PivotClause
          (Whitespace " ")
          (KeywordPivot "PIVOT")
          (Whitespace " ")
          (LParen "(")
          (CallExpression
            (Identifier "SUM")
            (LParen "(")
            (Identifier "val")
            (RParen ")"))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "col")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (StringLiteral
              (String "'a'"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "alias_a")
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'b'"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "alias_b")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// BigQuery PIVOT rotates rows into columns
#[test]
fn bigquery__select__pivot__basic__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM sales PIVOT (SUM(amount) FOR quarter IN (Q1, Q2))",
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
            (Identifier "Q1")
            (Comma ",")
            (Whitespace " ")
            (Identifier "Q2")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}
