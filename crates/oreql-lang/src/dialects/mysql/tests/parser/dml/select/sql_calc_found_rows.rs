use super::*;

#[test]
fn mysql__select__sql_calc_found_rows__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_CALC_FOUND_ROWS id FROM users LIMIT 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlCalcFoundRows "SQL_CALC_FOUND_ROWS")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "users")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn mysql__select__sql_calc_found_rows_star__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_CALC_FOUND_ROWS * FROM t LIMIT 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlCalcFoundRows "SQL_CALC_FOUND_ROWS")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn mysql__select__sql_calc_found_rows_col__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_CALC_FOUND_ROWS a, b FROM t WHERE a > 0 LIMIT 5",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlCalcFoundRows "SQL_CALC_FOUND_ROWS")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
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
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}
