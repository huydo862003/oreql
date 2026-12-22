use super::*;

/// Snowflake named window clause: multiple aggs over same named window
#[test]
fn snowflake__select__window_named_multiple__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT a, SUM(b) OVER w, AVG(b) OVER w FROM t WINDOW w AS (PARTITION BY c ORDER BY a)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "b")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (Whitespace " ")
        (Identifier "w"))
      (Comma ",")
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "AVG")
          (LParen "(")
          (Identifier "b")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (Whitespace " ")
        (Identifier "w"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WindowClause
    (Whitespace " ")
    (KeywordWindow "WINDOW")
    (WindowDefinition
      (Whitespace " ")
      (Identifier "w")
      (Whitespace " ")
      (KeywordAs "AS")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (PartitionByClause
          (KeywordPartitionBy "PARTITION BY")
          (Whitespace " ")
          (Identifier "c"))
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")")))))"#
  );
}

/// Snowflake named window clause - ROW_NUMBER without partition
#[test]
fn snowflake__select__window_named_no_partition__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT a, ROW_NUMBER() OVER w FROM t WINDOW w AS (ORDER BY a)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "ROW_NUMBER")
          (LParen "(")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (Whitespace " ")
        (Identifier "w"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WindowClause
    (Whitespace " ")
    (KeywordWindow "WINDOW")
    (WindowDefinition
      (Whitespace " ")
      (Identifier "w")
      (Whitespace " ")
      (KeywordAs "AS")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")")))))"#
  );
}
