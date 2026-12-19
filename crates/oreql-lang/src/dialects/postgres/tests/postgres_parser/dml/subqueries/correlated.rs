use super::*;

/// Correlated subquery in SELECT list referencing outer table
#[test]
fn postgres__subquery__correlated__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, (SELECT MAX(b) FROM s WHERE s.a_id = t.id) FROM t",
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
            (Identifier "MAX")
            (LParen "(")
            (Identifier "b")
            (RParen ")")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "s"))))
        (WhereClause
          (Whitespace " ")
          (KeywordWhere "WHERE")
          (BinaryExpression
            (DotExpression
              (Whitespace " ")
              (Identifier "s")
              (Dot ".")
              (Identifier "a_id"))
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
