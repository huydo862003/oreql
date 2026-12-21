use super::*;

#[test]
fn oracle__window__rows_between__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT SUM(sal) OVER (ORDER BY id ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING) FROM emp",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "sal")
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
          (WindowFrame
            (Whitespace " ")
            (KeywordRows "ROWS")
            (Whitespace " ")
            (KeywordBetween "BETWEEN")
            (WindowFrameBound
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordPreceding "PRECEDING"))
            (Whitespace " ")
            (KeywordAnd "AND")
            (WindowFrameBound
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordFollowing "FOLLOWING")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp"))))"#
  );
}
