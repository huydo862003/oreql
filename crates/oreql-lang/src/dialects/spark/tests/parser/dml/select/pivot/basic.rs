use super::*;

/// Spark PIVOT rotates rows into columns
#[test]
fn spark__select__pivot__basic__should_parse() {
  assert_tree!(
    SparkDialect,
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
