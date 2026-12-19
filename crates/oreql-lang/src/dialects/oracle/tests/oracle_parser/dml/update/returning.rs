use super::*;

#[test]
fn oracle__update__returning_into__should_parse() {
  assert_tree!(
    OracleDialect,
    "UPDATE emp SET sal = sal * 1.1 WHERE id = 1 RETURNING sal INTO v_sal",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "emp")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "sal")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "sal")
        (Operator
          (Whitespace " ")
          (Star "*"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1.1")))))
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
        (Number "1"))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (ColumnReference
      (Whitespace " ")
      (Identifier "sal")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "v_sal"))))"#
  );
}
