use super::*;

#[test]
fn mysql__update__order_by_limit__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t SET v = 1 ORDER BY id LIMIT 10",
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
      (Identifier "v")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn mysql__update__limit_only__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t SET v = 1 LIMIT 10",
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
      (Identifier "v")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn mysql__update__order_by_only__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t SET v = 1 ORDER BY id DESC",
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
      (Identifier "v")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}
