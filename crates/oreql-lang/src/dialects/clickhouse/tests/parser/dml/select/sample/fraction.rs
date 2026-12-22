use super::*;

/// ClickHouse `SAMPLE n` table sampling modifier
#[test]
fn clickhouse__select__sample__fraction__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM t SAMPLE 0.1",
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
          (KeywordSample "SAMPLE")
          (NumberLiteral
            (Whitespace " ")
            (Number "0.1")))))))"#
  );
}
