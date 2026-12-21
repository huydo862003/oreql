use super::*;

#[test]
fn postgres__select__aggregate_filter_without_over__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT COUNT(*) FILTER (WHERE active = true) FROM users",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (FilterExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "COUNT")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordFilter "FILTER")
        (Whitespace " ")
        (LParen "(")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "active")
          (Operator
            (Whitespace " ")
            (Eq "="))
          (BooleanLiteral
            (Whitespace " ")
            (KeywordTrue "true")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "users"))))"#
  );
}
