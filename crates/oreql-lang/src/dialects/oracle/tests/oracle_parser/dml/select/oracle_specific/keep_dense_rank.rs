use super::*;

#[test]
fn oracle__select__keep_dense_rank_first__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT dept_id, MAX(sal) KEEP (DENSE_RANK FIRST ORDER BY hire_date) FROM emp GROUP BY dept_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept_id")
      (Comma ",")
      (KeepExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "MAX")
          (LParen "(")
          (Identifier "sal")
          (RParen ")"))
        (Whitespace " ")
        (KeywordKeep "KEEP")
        (Whitespace " ")
        (LParen "(")
        (KeywordDenseRank "DENSE_RANK")
        (Whitespace " ")
        (KeywordFirst "FIRST")
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "hire_date")))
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
    (Whitespace " ")
    (Identifier "dept_id")))"#
  );
}
