use super::*;

#[test]
fn hive__subquery__in_subquery__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"SELECT a FROM t WHERE a IN (SELECT a FROM t2)"#,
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
    (InExpression
      (Whitespace " ")
      (Identifier "a")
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
              (Identifier "a")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "t2")))))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__subquery__not_in_subquery__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"SELECT a FROM t WHERE a NOT IN (SELECT a FROM t2)"#,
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
    (InExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordNot "NOT")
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
              (Identifier "a")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "t2")))))
      (RParen ")"))))"#
  );
}
