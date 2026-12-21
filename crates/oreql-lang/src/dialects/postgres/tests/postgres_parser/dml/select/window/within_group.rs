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
