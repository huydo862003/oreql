use super::*;

/// UPDATE with FROM clause for joining another table
#[test]
fn update_from() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t SET a = s.a FROM s WHERE t.id = s.id",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "s"))
        (Dot ".")
        (Identifier "a"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "s")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "t"))
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "s"))
        (Dot ".")
        (Identifier "id")))))"#
  );
}
