use super::*;

/// Scalar subquery in SELECT clause
#[test]
fn sqlite__select__scalar_subquery__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT (SELECT count(*) FROM t)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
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
              (Identifier "t"))))
        (RParen ")")))))"#
  );
}

/// Scalar subquery alongside a column in SELECT clause
#[test]
fn sqlite__select__scalar_subquery_with_column__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, (SELECT max(b) FROM s) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (CallExpression
                (Whitespace " ")
                (Identifier "max")
                (LParen "(")
                (Identifier "b")
                (RParen ")"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "s"))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
