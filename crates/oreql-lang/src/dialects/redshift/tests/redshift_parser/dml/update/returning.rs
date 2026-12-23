use super::*;

#[test]
fn redshift__update__returning__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UPDATE t SET a = 1 WHERE id = 2 RETURNING id",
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
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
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
        (Number "2"))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}
