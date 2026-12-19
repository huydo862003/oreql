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
    (ColumnReference
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "users"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}
