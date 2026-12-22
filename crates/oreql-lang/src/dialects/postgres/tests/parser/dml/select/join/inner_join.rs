use super::*;

#[test]
fn postgres__select__inner_join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t INNER JOIN s ON t.id = s.id",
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
      (KeywordInner "INNER")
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
            (Identifier "id")))))))"#
  );
}

#[test]
fn postgres__select__inner_join__three_tables__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t INNER JOIN s ON t.id = s.id INNER JOIN r ON s.id = r.id",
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
      (JoinExpression
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordInner "INNER")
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
              (Identifier "id")))))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "r"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "r")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}
