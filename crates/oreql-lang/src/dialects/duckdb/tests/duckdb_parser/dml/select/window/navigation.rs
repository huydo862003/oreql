use super::*;

#[test]
fn duckdb__select__window__lead__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT LEAD(salary, 1) OVER (ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "LEAD")
          (LParen "(")
          (Identifier "salary")
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))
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
fn duckdb__select__window__lag__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT LAG(salary) OVER (PARTITION BY dept ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "LAG")
          (LParen "(")
          (Identifier "salary")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (PartitionByClause
            (KeywordPartitionBy "PARTITION BY")
            (Whitespace " ")
            (Identifier "dept"))
          (OrderByClause
            (Whitespace " ")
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
fn duckdb__select__window__first_value__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT FIRST_VALUE(salary) OVER (PARTITION BY dept ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "FIRST_VALUE")
          (LParen "(")
          (Identifier "salary")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (PartitionByClause
            (KeywordPartitionBy "PARTITION BY")
            (Whitespace " ")
            (Identifier "dept"))
          (OrderByClause
            (Whitespace " ")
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
fn duckdb__select__window__sum_over__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT SUM(salary) OVER (PARTITION BY dept) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "salary")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (PartitionByClause
            (KeywordPartitionBy "PARTITION BY")
            (Whitespace " ")
            (Identifier "dept"))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
