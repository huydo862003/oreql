use super::*;

/// Basic SAMPLE with percentage
#[test]
fn snowflake__select__sample_percent__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t SAMPLE (10)",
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
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")"))))))"#
  );
}
