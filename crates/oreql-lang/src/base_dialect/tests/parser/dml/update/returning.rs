use super::*;

/// UPDATE with RETURNING clause
#[test]
fn base__update__with_returning__should_parse() {
  assert_tree!(
    "UPDATE users SET age = 20 WHERE id = 1 RETURNING id, age",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "users"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "age")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "20"))))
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
    (Whitespace " ")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "age")))"#
  );
}

#[test]
fn base__update__returning_columns__should_parse() {
  assert_tree!(
    "UPDATE t SET a = 1 WHERE id = 1 RETURNING id, a",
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
        (Number "1"))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (Whitespace " ")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "a")))"#
  );
}

#[test]
fn base__update__returning_expression__should_parse() {
  assert_tree!(
    "UPDATE orders SET total = total * 1.1 RETURNING id, total",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "orders"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "total")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "total")
        (Operator
          (Whitespace " ")
          (Star "*"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1.1")))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (Whitespace " ")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "total")))"#
  );
}
