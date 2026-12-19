use super::*;

#[test]
fn mysql__delete__multi_table_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELETE t1 FROM t1 JOIN t2 ON t1.id = t2.id WHERE t2.flag = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (TableReference
    (Whitespace " ")
    (Identifier "t1"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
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
            (Identifier "id"))))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "flag"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn mysql__delete__order_by_limit__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELETE FROM t ORDER BY id LIMIT 10",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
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
