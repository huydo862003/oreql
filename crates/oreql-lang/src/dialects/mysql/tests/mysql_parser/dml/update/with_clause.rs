use super::*;

/// UPDATE with subquery in SET clause
#[test]
fn mysql__update__with_subquery_in_set__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t SET a = (SELECT MAX(a) FROM s)",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (CallExpression
                (Whitespace " ")
                (Identifier "MAX")
                (LParen "(")
                (Identifier "a")
                (RParen ")"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "s"))))
        (RParen ")")))))"#
  );
}
