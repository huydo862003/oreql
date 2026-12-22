use super::*;

/// Snowflake ASOF JOIN MATCH_CONDITION (cond) ON
#[test]
fn snowflake__select__asof_join__match_condition__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t ASOF JOIN s MATCH_CONDITION (t.ts >= s.ts) ON t.id = s.id",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordAsof "ASOF")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
      (MatchConditionClause
        (Whitespace " ")
        (KeywordMatchCondition "MATCH_CONDITION")
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (DotExpression
            (Identifier "t")
            (Dot ".")
            (Identifier "ts"))
          (Operator
            (Whitespace " ")
            (Gte ">="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "ts")))
        (RParen ")"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/// Snowflake ASOF JOIN: time-series matching join
#[test]
fn snowflake__select__asof_join__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t ASOF JOIN s ON t.id = s.id",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordAsof "ASOF")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}
