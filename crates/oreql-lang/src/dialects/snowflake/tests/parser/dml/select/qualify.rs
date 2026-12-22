use super::*;

/// Snowflake QUALIFY clause filters window function results (Snowflake-specific extension)
#[test]
fn snowflake__select__qualify__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT id, ROW_NUMBER() OVER (PARTITION BY dept ORDER BY salary DESC) AS rn FROM emp QUALIFY rn = 1",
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
      (Identifier "emp")))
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
