use super::*;

/// Correlated subquery in SELECT list
#[test]
fn mysql__subquery__correlated__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT a, (SELECT max(b) FROM u WHERE u.id = t.id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (CallExpression
            (Whitespace " ")
            (Identifier "max")
            (LParen "(")
            (Identifier "b")
            (RParen ")")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "u"))))
        (WhereClause
          (Whitespace " ")
          (KeywordWhere "WHERE")
          (BinaryExpression
            (DotExpression
              (Whitespace " ")
              (Identifier "u")
              (Dot ".")
              (Identifier "id"))
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "t")
              (Dot ".")
              (Identifier "id")))))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
