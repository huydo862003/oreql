use super::*;

/// WITHIN GROUP ordered-set aggregate
#[test]
fn postgres__select__within_group__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY salary) FROM employees",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WithinGroupExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "PERCENTILE_CONT")
          (LParen "(")
          (NumberLiteral
            (Number "0.5"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordWithinGroup "WITHIN GROUP")
        (Whitespace " ")
        (LParen "(")
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "salary")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees"))))"#
  );
}

#[test]
fn postgres__select__within_group_percentile__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT percentile_cont(0.5) WITHIN GROUP (ORDER BY a) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WithinGroupExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "percentile_cont")
          (LParen "(")
          (NumberLiteral
            (Number "0.5"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordWithinGroup "WITHIN GROUP")
        (Whitespace " ")
        (LParen "(")
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn postgres__select__within_group_rank__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT rank(1) WITHIN GROUP (ORDER BY a) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WithinGroupExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "rank")
          (LParen "(")
          (NumberLiteral
            (Number "1"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordWithinGroup "WITHIN GROUP")
        (Whitespace " ")
        (LParen "(")
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
