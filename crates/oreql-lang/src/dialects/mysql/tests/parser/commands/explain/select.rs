use super::*;

#[test]
fn mysql__explain__select__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN SELECT * FROM users",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "users")))))"#
  );
}

#[test]
fn mysql__explain__select_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN SELECT a, b FROM t JOIN s ON t.id = s.id",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (JoinExpression
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordJoin "JOIN")
        (TableExpression
          (Whitespace " ")
          (Identifier "s"))
        (JoinOnClause
          (Whitespace " ")
          (KeywordOn "ON")
          (BinaryExpression
            (DotExpression
              (Whitespace " ")
              (Identifier "t")
              (Dot ".")
              (Identifier "id"))
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "s")
              (Dot ".")
              (Identifier "id"))))))))"#
  );
}
