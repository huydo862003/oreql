use super::*;

/// SELECT with GROUP BY and HAVING count filter
#[test]
fn sqlite__select_statement__with_count_in_having__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, count(*) FROM t GROUP BY a HAVING count(*) > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (CallExpression
      (Whitespace " ")
      (Identifier "count")
      (LParen "(")
      (StarExpression
        (Star "*"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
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

/// SELECT with HAVING using SUM aggregate
#[test]
fn sqlite__select_statement__with_sum_in_having__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t GROUP BY a HAVING sum(b) > 100",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "sum")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "100")))))"#
  );
}
