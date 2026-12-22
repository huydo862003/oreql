use super::*;

/// SAMPLE with explicit BERNOULLI method
#[test]
fn snowflake__select__sample_bernoulli__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t SAMPLE BERNOULLI (25)",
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
          (Identifier "BERNOULLI")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "25"))
          (RParen ")"))))))"#
  );
}
