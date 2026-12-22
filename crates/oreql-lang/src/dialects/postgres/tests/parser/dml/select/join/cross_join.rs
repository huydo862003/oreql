use super::*;

#[test]
fn postgres__select__cross_join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t CROSS JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

#[test]
fn postgres__select__cross_join__with_alias__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a.*, b.* FROM t a CROSS JOIN s b",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Star "*"))
      (Comma ",")
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "b")
        (Dot ".")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "t")
          (Whitespace " ")
          (Identifier "a")))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "s")
          (Whitespace " ")
          (Identifier "b"))))))"#
  );
}
