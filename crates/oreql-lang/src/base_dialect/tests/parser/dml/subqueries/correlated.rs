use super::*;

/// Correlated subquery referencing outer query's column
#[test]
fn base__subquery__correlated__should_parse() {
  assert_tree!(
    "SELECT a FROM t WHERE a > (SELECT AVG(a) FROM t2 WHERE t2.cat = t.cat)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (CallExpression
                (Whitespace " ")
                (Identifier "AVG")
                (LParen "(")
                (Identifier "a")
                (RParen ")"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "t2")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (DotExpression
                (Whitespace " ")
                (Identifier "t2")
                (Dot ".")
                (Identifier "cat"))
              (Operator
                (Whitespace " ")
                (Eq "="))
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "cat")))))
        (RParen ")")))))"#
  );
}

#[test]
fn base__subquery__correlated_in__should_parse() {
  assert_tree!(
    "SELECT id FROM employees e WHERE e.dept_id IN (SELECT id FROM departments WHERE name = 'Sales')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "employees")
        (Whitespace " ")
        (Identifier "e"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (InExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "e")
        (Dot ".")
        (Identifier "dept_id"))
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (SubqueryExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (Whitespace " ")
              (Identifier "id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "departments")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (Whitespace " ")
              (Identifier "name")
              (Operator
                (Whitespace " ")
                (Eq "="))
              (StringLiteral
                (Whitespace " ")
                (String "'Sales'"))))))
      (RParen ")"))))"#
  );
}
