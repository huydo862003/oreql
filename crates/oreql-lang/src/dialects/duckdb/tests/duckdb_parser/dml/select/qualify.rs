use super::*;

#[test]
fn duckdb__select__qualify__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id, row_number() OVER (PARTITION BY dept ORDER BY salary DESC) AS rn FROM t QUALIFY rn = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (AliasExpression
        (WindowCallExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "row_number")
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
      (Identifier "t")))
  (QualifyClause
    (Whitespace " ")
    (KeywordQualify "QUALIFY")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "rn")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn duckdb__select__qualify__with_where__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id FROM t WHERE active QUALIFY rank() OVER (ORDER BY id) <= 3",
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
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "active"))
  (QualifyClause
    (Whitespace " ")
    (KeywordQualify "QUALIFY")
    (BinaryExpression
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "rank")
          (LParen "(")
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
          (RParen ")")))
      (Operator
        (Whitespace " ")
        (Lte "<="))
      (NumberLiteral
        (Whitespace " ")
        (Number "3")))))"#
  );
}
