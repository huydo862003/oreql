use super::*;

#[test]
fn mysql__update__multi_table_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t1 JOIN t2 ON t1.id = t2.id SET t1.v = t2.v",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (JoinExpression
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t1")))
    (Whitespace " ")
    (KeywordJoin "JOIN")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t2")))
    (JoinOnClause
      (Whitespace " ")
      (KeywordOn "ON")
      (BinaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t1")
          (Dot ".")
          (Identifier "id"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "t2")
          (Dot ".")
          (Identifier "id")))))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "v"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "v")))))"#
  );
}

#[test]
fn mysql__update__order_by_limit__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t SET v = 1 ORDER BY id LIMIT 10",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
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
