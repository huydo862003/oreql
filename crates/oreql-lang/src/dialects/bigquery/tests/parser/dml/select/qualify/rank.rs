use super::*;

#[test]
fn bigquery__select__qualify_rank__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT name, dept, salary FROM emp QUALIFY RANK() OVER (PARTITION BY dept ORDER BY salary DESC) = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "name")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (Whitespace " ")
      (Identifier "salary")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp")))
  (QualifyClause
    (Whitespace " ")
    (KeywordQualify "QUALIFY")
    (BinaryExpression
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "RANK")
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
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
