use super::*;

/// SAMPLE with SYSTEM method
#[test]
fn snowflake__select__sample_system__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t SAMPLE SYSTEM (5)",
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
          (Identifier "SYSTEM")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "5"))
          (RParen ")"))))))"#
  );
}
