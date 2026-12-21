use super::*;

/// FETCH FIRST n ROWS ONLY (Oracle 12c+)
#[test]
fn oracle__select__fetch_first__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t ORDER BY a FETCH FIRST 10 ROWS ONLY",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (KeywordA "a")))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );
}

/// Oracle FETCH FIRST 5 PERCENT ROWS WITH TIES
#[test]
fn oracle__select__fetch_percent_with_ties__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t ORDER BY a FETCH FIRST 5 PERCENT ROWS WITH TIES",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (KeywordA "a")))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Whitespace " ")
    (KeywordPercent "PERCENT")
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordTies "TIES")))"#
  );
}
