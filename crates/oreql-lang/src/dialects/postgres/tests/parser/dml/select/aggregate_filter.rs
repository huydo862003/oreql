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

#[test]
fn postgres__select__aggregate_filter_expr__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT count(*) FILTER (WHERE a > 10) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (FilterExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "count")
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
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "10")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn postgres__select__aggregate_filter_multiple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT sum(a) FILTER (WHERE a > 0), avg(a) FILTER (WHERE a < 100) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (FilterExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "sum")
          (LParen "(")
          (Identifier "a")
          (RParen ")"))
        (Whitespace " ")
        (KeywordFilter "FILTER")
        (Whitespace " ")
        (LParen "(")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))
      (Comma ",")
      (FilterExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "avg")
          (LParen "(")
          (Identifier "a")
          (RParen ")"))
        (Whitespace " ")
        (KeywordFilter "FILTER")
        (Whitespace " ")
        (LParen "(")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Lt "<"))
          (NumberLiteral
            (Whitespace " ")
            (Number "100")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
