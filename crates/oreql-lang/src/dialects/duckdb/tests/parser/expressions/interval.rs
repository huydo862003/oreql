use super::*;

/// DuckDB `(ts1 - ts2) DAY TO SECOND` interval subtraction with qualifier
#[test]
fn duckdb__interval_day_to_second__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT (ts1 - ts2) DAY TO SECOND FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (IntervalQualifiedExpression
        (ParenExpression
          (Whitespace " ")
          (LParen "(")
          (BinaryExpression
            (Identifier "ts1")
            (Operator
              (Whitespace " ")
              (Minus "-"))
            (Whitespace " ")
            (Identifier "ts2"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordDay "DAY")
        (Whitespace " ")
        (KeywordTo "TO")
        (Whitespace " ")
        (KeywordSecond "SECOND"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
