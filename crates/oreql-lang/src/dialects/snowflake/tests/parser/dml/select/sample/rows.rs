use super::*;

/// SAMPLE with ROWS unit
#[test]
fn snowflake__select__sample_rows__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t SAMPLE (100 ROWS)",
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
            (Number "100"))
          (Whitespace " ")
          (KeywordRows "ROWS")
          (RParen ")"))))))"#
  );
}

/// Snowflake SAMPLE ROW(n): rows method alias for BERNOULLI
#[test]
fn snowflake__select__sample_row__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t SAMPLE ROW (10)",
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
          (KeywordRow "ROW")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")"))))))"#
  );
}
