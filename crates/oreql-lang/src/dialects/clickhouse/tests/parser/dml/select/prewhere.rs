use super::*;

/// SELECT with PREWHERE clause (ClickHouse-specific early filter)
#[test]
fn clickhouse__select__prewhere__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT id, name FROM users PREWHERE active = 1 WHERE age > 18",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "users")))
  (PrewhereClause
    (Whitespace " ")
    (KeywordPrewhere "PREWHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "age")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "18")))))"#
  );
}
