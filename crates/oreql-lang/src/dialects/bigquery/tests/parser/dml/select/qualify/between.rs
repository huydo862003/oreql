use super::*;

#[test]
fn bigquery__select__qualify_between__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT id, ROW_NUMBER() OVER (ORDER BY id) AS rn FROM t QUALIFY rn BETWEEN 1 AND 5",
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
    (BetweenExpression
      (Whitespace " ")
      (Identifier "rn")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (NumberLiteral
        (Whitespace " ")
        (Number "5")))))"#
  );
}
