use super::*;

/// T-SQL DELETE TOP (n) FROM t WHERE predicate
#[test]
fn tsql__delete__top__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DELETE TOP (5) FROM t WHERE id > 10",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (TopClause
    (Whitespace " ")
    (KeywordTop "TOP")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "5"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))))"#
  );
}
