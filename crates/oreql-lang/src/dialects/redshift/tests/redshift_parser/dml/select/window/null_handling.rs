use super::*;

#[test]
fn redshift__window__lag_ignore_nulls__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT LAG(col IGNORE NULLS) OVER (ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "LAG")
          (LParen "(")
          (UnaryExpression
            (Identifier "col")
            (Operator
              (Whitespace " ")
              (KeywordIgnore "IGNORE")
              (Whitespace " ")
              (KeywordNulls "NULLS")))
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__window__lead_ignore_nulls__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT LEAD(col IGNORE NULLS) OVER (ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "LEAD")
          (LParen "(")
          (UnaryExpression
            (Identifier "col")
            (Operator
              (Whitespace " ")
              (KeywordIgnore "IGNORE")
              (Whitespace " ")
              (KeywordNulls "NULLS")))
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__window__first_value_ignore_nulls__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT FIRST_VALUE(col IGNORE NULLS) OVER (ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "FIRST_VALUE")
          (LParen "(")
          (UnaryExpression
            (Identifier "col")
            (Operator
              (Whitespace " ")
              (KeywordIgnore "IGNORE")
              (Whitespace " ")
              (KeywordNulls "NULLS")))
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__window__last_value_ignore_nulls__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT LAST_VALUE(col IGNORE NULLS) OVER (ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "LAST_VALUE")
          (LParen "(")
          (UnaryExpression
            (Identifier "col")
            (Operator
              (Whitespace " ")
              (KeywordIgnore "IGNORE")
              (Whitespace " ")
              (KeywordNulls "NULLS")))
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__window__nth_value_ignore_nulls__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT NTH_VALUE(col, 2 IGNORE NULLS) OVER (ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "NTH_VALUE")
          (LParen "(")
          (Identifier "col")
          (Comma ",")
          (UnaryExpression
            (NumberLiteral
              (Whitespace " ")
              (Number "2"))
            (Operator
              (Whitespace " ")
              (KeywordIgnore "IGNORE")
              (Whitespace " ")
              (KeywordNulls "NULLS")))
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
