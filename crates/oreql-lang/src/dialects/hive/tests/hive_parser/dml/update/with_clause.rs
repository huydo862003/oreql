use super::*;

#[test]
fn hive__update__subquery_in_set__should_parse() {
  assert_tree!(
    HiveDialect,
    "UPDATE t SET col = (SELECT MAX(val) FROM src) WHERE id = 1",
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
      (Identifier "col")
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
                (Identifier "val")
                (RParen ")"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "src"))))
        (RParen ")"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
