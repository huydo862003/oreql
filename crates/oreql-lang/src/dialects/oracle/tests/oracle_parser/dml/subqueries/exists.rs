use super::*;

#[test]
fn oracle__subquery__exists__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t WHERE EXISTS (SELECT 1 FROM u)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (ExistsExpression
      (Whitespace " ")
      (KeywordExists "EXISTS")
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "u"))))
        (RParen ")")))))"#
  );
}
