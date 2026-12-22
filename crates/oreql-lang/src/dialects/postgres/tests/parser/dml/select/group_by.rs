use super::*;

/// Simple GROUP BY
#[test]
fn postgres__select__group_by__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, COUNT(*) FROM t GROUP BY a",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a")))"#
  );
}

/// GROUP BY with multiple columns
#[test]
fn postgres__select__group_by_multi_col__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, b, COUNT(*) FROM t GROUP BY a, b",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")))"#
  );
}

/// GROUP BY with ROLLUP
#[test]
fn postgres__select__group_by_rollup__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, SUM(b) FROM t GROUP BY ROLLUP (a)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Rollup
      (Whitespace " ")
      (KeywordRollup "ROLLUP")
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (RParen ")"))))"#
  );
}

/// GROUP BY with GROUPING SETS
#[test]
fn postgres__select__group_by_grouping_sets__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, SUM(b) FROM t GROUP BY GROUPING SETS ((a), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (GroupingSets
      (Whitespace " ")
      (KeywordGroupingSets "GROUPING SETS")
      (Whitespace " ")
      (LParen "(")
      (ParenExpression
        (LParen "(")
        (Identifier "a")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}
