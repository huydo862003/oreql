use super::*;

/// BigQuery TABLESAMPLE SYSTEM (n PERCENT) clause
#[test]
fn bigquery__select__tablesample_system__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM t TABLESAMPLE SYSTEM (10 PERCENT)",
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
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (KeywordSystem "SYSTEM")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (Whitespace " ")
          (KeywordPercent "PERCENT")
          (RParen ")"))))))"#
  );
}
