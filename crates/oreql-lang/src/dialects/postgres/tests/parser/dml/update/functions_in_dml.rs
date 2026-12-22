use super::*;

/// UPDATE with function calls in SET
#[test]
fn postgres__update__functions_in_set__should_parse() {
  assert_tree!(
    PostgresDialect,
    "UPDATE t SET a = NOW(), b = COALESCE(c, 0)",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "NOW")
        (LParen "(")
        (RParen ")")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (Identifier "COALESCE")
        (LParen "(")
        (Identifier "c")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))
        (RParen ")")))))"#
  );
}

#[test]
fn postgres__update__functions_now__should_parse() {
  assert_tree!(
    PostgresDialect,
    "UPDATE t SET updated_at = NOW() WHERE id = 1",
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
      (Identifier "updated_at")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (Identifier "NOW")
        (LParen "(")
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

#[test]
fn postgres__update__functions_coalesce__should_parse() {
  assert_tree!(
    PostgresDialect,
    "UPDATE t SET a = COALESCE(b, 0) WHERE id = 1",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "COALESCE")
        (LParen "(")
        (Identifier "b")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))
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
