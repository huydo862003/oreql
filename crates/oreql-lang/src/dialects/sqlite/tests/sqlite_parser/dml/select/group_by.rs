use super::*;

/// SELECT with GROUP BY and HAVING clauses
#[test]
fn select_group_by_having() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t GROUP BY a HAVING count(*) > 1",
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
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
