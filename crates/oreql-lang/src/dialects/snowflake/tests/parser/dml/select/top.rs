use super::*;

/// Snowflake SELECT TOP n: limit rows via TOP clause
#[test]
fn snowflake__select__top__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT TOP 10 col FROM t",
    "(SelectStatement
  (SelectClause
    (KeywordSelect \"SELECT\")
    (TopClause
      (Whitespace \" \")
      (KeywordTop \"TOP\")
      (NumberLiteral
        (Whitespace \" \")
        (Number \"10\")))
    (SelectExpressionList
      (Whitespace \" \")
      (Identifier \"col\")))
  (FromClause
    (Whitespace \" \")
    (KeywordFrom \"FROM\")
    (TableExpression
      (Whitespace \" \")
      (Identifier \"t\"))))"
  );
}
