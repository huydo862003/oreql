use super::*;

/// BigQuery SELECT * EXCEPT(col) excludes specific columns from wildcard expansion
#[test]
fn bigquery__select__star_except__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * EXCEPT (id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordExcept "EXCEPT")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
