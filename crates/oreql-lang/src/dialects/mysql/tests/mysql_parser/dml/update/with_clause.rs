use super::*;

/// UPDATE with subquery in SET clause
#[test]
fn mysql__update__with_subquery_in_set() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t SET a = (SELECT MAX(a) FROM s)",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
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
            (CallExpression
              (Whitespace " ")
              (Identifier "MAX")
              (LParen "(")
              (Identifier "a")
              (RParen ")")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (TableReference
                (Whitespace " ")
                (Identifier "s")))))
        (RParen ")")))))"#
  );
}
