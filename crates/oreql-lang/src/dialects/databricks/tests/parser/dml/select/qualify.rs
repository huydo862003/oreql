use super::*;

/// Databricks BETWEEN predicate in WHERE clause
#[test]
fn databricks__dml__between_predicate__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t WHERE dt BETWEEN '2024-01-01' AND '2024-01-31'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BetweenExpression
      (Whitespace " ")
      (Identifier "dt")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (StringLiteral
        (Whitespace " ")
        (String "'2024-01-01'"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (StringLiteral
        (Whitespace " ")
        (String "'2024-01-31'")))))"#
  );
}

/// Databricks QUALIFY with PARTITION BY in window specification
#[test]
fn databricks__dml__qualify_partition_by__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t QUALIFY ROW_NUMBER() OVER (PARTITION BY col ORDER BY id) = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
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
            (Identifier "col"))
          (OrderByClause
            (Whitespace " ")
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")")))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// Databricks QUALIFY clause filters rows after window function evaluation
#[test]
fn databricks__select__qualify__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT id, ROW_NUMBER() OVER (ORDER BY id) AS rn FROM t QUALIFY rn = 1",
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
            (OrderByClause
              (KeywordOrderBy "ORDER BY")
              (OrderedExpression
                (Whitespace " ")
                (Identifier "id")))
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
