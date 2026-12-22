use super::*;

/// UPDATE with multiple SET assignments
#[test]
fn base__update__multi_column_set__should_parse() {
  assert_tree!(
    "UPDATE t SET a = 1, b = 'x', c = NULL",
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
        (Number "1")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'x'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "c")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

#[test]
fn base__update__tree_snapshot__should_parse() {
  assert_tree!(
    "UPDATE users SET age = 20 WHERE id = 1",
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
        (Number "1")))))"#
  );
}

/// UPDATE with multi-column SET using row-value constructor - ISO SQL E151
#[test]
fn base__update__multi_column_set_row_constructor__should_parse() {
  assert_tree!(
    "UPDATE t SET (a, b) = (1, 2)",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")")))))"#
  );
}
