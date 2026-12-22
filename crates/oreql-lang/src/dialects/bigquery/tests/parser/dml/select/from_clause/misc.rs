use super::*;

/// BigQuery FOR SYSTEM_TIME AS OF expr (time travel): reads historical table version at a timestamp
#[test]
fn bigquery__dml__time_travel__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM t FOR SYSTEM_TIME AS OF TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL 1 HOUR)",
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
        (Whitespace " ")
        (Identifier "t")
        (ForSystemTimeClause
          (Whitespace " ")
          (KeywordFor "FOR")
          (Whitespace " ")
          (KeywordSystemTime "SYSTEM_TIME")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (KeywordOf "OF")
          (CallExpression
            (Whitespace " ")
            (Identifier "TIMESTAMP_SUB")
            (LParen "(")
            (CallExpression
              (CallExpression
                (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))
              (LParen "(")
              (RParen ")"))
            (Comma ",")
            (IntervalLiteral
              (Whitespace " ")
              (KeywordInterval "INTERVAL")
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (Identifier "HOUR"))
            (RParen ")")))))))"#
  );
}
