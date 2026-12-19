use super::*;

/// JOIN with USING clause
#[test]
fn postgres__select__join_using__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t JOIN s USING (id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s")))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (ColumnReference
          (Identifier "id"))
        (RParen ")")))))"#
  );
}
