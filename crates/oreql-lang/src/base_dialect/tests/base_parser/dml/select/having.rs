use super::*;

/// HAVING with aggregate function
#[test]
fn base__select__with_having_count__should_parse() {
  assert_tree!(
    "SELECT a, count(b) FROM t GROUP BY a HAVING count(b) > 1",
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
      (Identifier "b")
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
        (Identifier "b")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// HAVING with sum aggregate
#[test]
fn base__select__with_having_sum__should_parse() {
  assert_tree!(
    "SELECT a FROM t GROUP BY a HAVING sum(a) >= 100",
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
        (Identifier "a")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gte ">="))
      (NumberLiteral
        (Whitespace " ")
        (Number "100")))))"#
  );
}
