use super::*;

/// ClickHouse `SAMPLE n OFFSET m` table sampling with offset
#[test]
fn clickhouse__select__sample__with_offset__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM t SAMPLE 0.1 OFFSET 0.5",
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
            (Number "0.1"))
          (Whitespace " ")
          (KeywordOffset "OFFSET")
          (NumberLiteral
            (Whitespace " ")
            (Number "0.5")))))))"#
  );
}
