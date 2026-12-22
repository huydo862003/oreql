use super::*;

#[test]
fn oracle__select__group_by_rollup__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT dept, job, SUM(sal) FROM emp GROUP BY ROLLUP (dept, job)",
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
        (Identifier "sal")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Rollup
      (Whitespace " ")
      (KeywordRollup "ROLLUP")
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
fn oracle__select__group_by_cube__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT dept, job, SUM(sal) FROM emp GROUP BY CUBE (dept, job)",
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
        (Identifier "sal")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp")))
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
fn oracle__select__group_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a, count(*) FROM t GROUP BY a",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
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
    (KeywordA "a")))"#
  );
}
