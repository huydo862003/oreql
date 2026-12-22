use super::*;

#[test]
fn oracle__window__partition_and_order_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT ROW_NUMBER() OVER (PARTITION BY dept ORDER BY sal DESC) FROM emp",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "ROW_NUMBER")
          (LParen "(")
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
              (Identifier "sal")
              (OrderByQualifier
                (Whitespace " ")
                (KeywordDesc "DESC"))))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp"))))"#
  );
}

#[test]
fn oracle__window__row_number__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT ROW_NUMBER() OVER (PARTITION BY dept ORDER BY salary DESC) AS rn FROM emp",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (WindowCallExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "ROW_NUMBER")
            (LParen "(")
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
                (Identifier "salary")
                (OrderByQualifier
                  (Whitespace " ")
                  (KeywordDesc "DESC"))))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "rn"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp"))))"#
  );
}
