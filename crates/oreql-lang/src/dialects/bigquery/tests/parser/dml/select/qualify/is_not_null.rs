use super::*;

#[test]
fn bigquery__select__qualify_not_null__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT id, LAG(salary) OVER (PARTITION BY dept ORDER BY salary) AS prev FROM emp QUALIFY prev IS NOT NULL",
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
                (Identifier "salary")))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "prev"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp")))
  (QualifyClause
    (Whitespace " ")
    (KeywordQualify "QUALIFY")
    (IsExpression
      (Whitespace " ")
      (Identifier "prev")
      (Whitespace " ")
      (KeywordIs "IS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}
