use super::*;

/// DuckDB PIVOT: aggregate rows into columns
#[test]
fn duckdb__select__pivot__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t PIVOT (SUM(sales) FOR region IN ('East', 'West'))",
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
            (Identifier "sales")
            (RParen ")"))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "region")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (StringLiteral
              (String "'East'"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'West'"))
            (RParen ")"))
          (RParen ")"))))))"#
  );
}
