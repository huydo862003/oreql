use super::*;

#[test]
fn redshift__select__group_by__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT dept, COUNT(*) FROM t GROUP BY dept",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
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
    (Identifier "dept")))"#
  );
}

#[test]
fn redshift__select__group_by_ordinal__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a, b FROM t GROUP BY 1, 2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))))"#
  );
}

#[test]
fn redshift__select__group_by_rollup__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT dept, COUNT(*) FROM t GROUP BY ROLLUP(dept)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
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
    (Rollup
      (Whitespace " ")
      (KeywordRollup "ROLLUP")
      (LParen "(")
      (Identifier "dept")
      (RParen ")"))))"#
  );
}

#[test]
fn redshift__select__group_by_cube__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT dept, job, SUM(salary) FROM t GROUP BY CUBE (dept, job)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (Whitespace " ")
      (Identifier "job")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "salary")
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
    (Cube
      (Whitespace " ")
      (KeywordCube "CUBE")
      (Whitespace " ")
      (LParen "(")
      (Identifier "dept")
      (Comma ",")
      (Whitespace " ")
      (Identifier "job")
      (RParen ")"))))"#
  );
}

#[test]
fn redshift__select__group_by_grouping_sets__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT dept, job, SUM(salary) FROM t GROUP BY GROUPING SETS ((dept), (job), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (Whitespace " ")
      (Identifier "job")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "salary")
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
        (Identifier "dept")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (Identifier "job")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}

#[test]
fn redshift__select__grouping_function__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a, GROUPING(a) FROM t GROUP BY GROUPING SETS ((a), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "GROUPING")
        (LParen "(")
        (Identifier "a")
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

#[test]
fn redshift__select__group_by_all__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a, b, SUM(c) FROM t GROUP BY ALL",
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
        (Identifier "SUM")
        (LParen "(")
        (Identifier "c")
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
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))))"#
  );
}
