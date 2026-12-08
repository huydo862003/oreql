use super::*;

/// SELECT with GROUP BY and HAVING
#[test]
fn select_group_by_having() {
  assert_tree!(
    "SELECT a, count(b) FROM t GROUP BY a HAVING count(b) > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (FunctionCall
      (ColumnReference
        (Whitespace " ")
        (Identifier "count"))
      (LParen "(")
      (ColumnReference
        (Identifier "b"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "count"))
        (LParen "(")
        (ColumnReference
          (Identifier "b"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// GROUP BY with mixed ROLLUP inline
#[test]
fn select_group_by_rollup() {
  assert_tree!(
    "SELECT a, b FROM t GROUP BY a, ROLLUP(b, c)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (Rollup
      (Whitespace " ")
      (KeywordRollup "ROLLUP")
      (LParen "(")
      (ColumnReference
        (Identifier "b"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "c"))
      (RParen ")"))))"#
  );
}

/// GROUP BY with CUBE inline
#[test]
fn select_group_by_cube() {
  assert_tree!(
    "SELECT a FROM t GROUP BY CUBE(a, b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Cube
      (Whitespace " ")
      (KeywordCube "CUBE")
      (LParen "(")
      (ColumnReference
        (Identifier "a"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "b"))
      (RParen ")"))))"#
  );
}
