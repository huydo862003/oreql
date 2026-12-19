use super::*;

/// DELETE with RETURNING single column
#[test]
fn postgres__delete__returning_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DELETE FROM t WHERE id = 1 RETURNING id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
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
      (Identifier "id"))))"#
  );
}

/// DELETE with RETURNING star
#[test]
fn postgres__delete__returning_star__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DELETE FROM t RETURNING *",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (StarExpression
      (Whitespace " ")
      (Star "*"))))"#
  );
}
