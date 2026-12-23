use super::*;

#[test]
fn redshift__select__all_clauses__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT dept, COUNT(*) cnt FROM employees WHERE active = 1 GROUP BY dept HAVING COUNT(*) > 5 ORDER BY cnt DESC LIMIT 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (AliasExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "COUNT")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "cnt"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "5"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "cnt")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}
