use super::*;

/// UPDATE with function calls in SET
#[test]
fn mysql__update__functions_in_set__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t SET a = COALESCE(b, 0), c = REPLACE(d, 'x', 'y')",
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
        (RParen ")")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "c")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (LParen "(")
        (Identifier "d")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'x'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'y'"))
        (RParen ")")))))"#
  );
}

#[test]
fn mysql__update__functions_in_set_now__should_parse() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__update__functions_in_set_coalesce__should_parse() {
  assert_tree!(
    MysqlDialect,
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
