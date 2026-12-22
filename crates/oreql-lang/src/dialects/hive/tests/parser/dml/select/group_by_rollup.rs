use super::*;

/// Hive GROUP BY col WITH ROLLUP adds rollup totals rows
#[test]
fn hive__select__group_by__with_rollup__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT dept, SUM(salary) FROM emp GROUP BY dept WITH ROLLUP",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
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
      (Identifier "emp")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRollup "ROLLUP")))"#
  );
}
/// Hive GROUP BY col WITH CUBE
#[test]
fn hive__select__group_by__with_cube__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT dept, SUM(salary) FROM emp GROUP BY dept WITH CUBE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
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
      (Identifier "emp")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordCube "CUBE")))"#
  );
}

/// Hive GROUP BY GROUPING SETS ((dept), ())
#[test]
fn hive__select__group_by__grouping_sets__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT dept, SUM(salary) FROM emp GROUP BY GROUPING SETS ((dept), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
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
      (Identifier "emp")))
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
        (RParen ")"))
      (RParen ")"))))"#
  );
}
