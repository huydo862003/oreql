use super::*;

#[test]
fn oracle__select__fetch_first_percent_with_ties__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id FROM t FETCH FIRST 5 PERCENT ROWS WITH TIES",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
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

#[test]
fn oracle__select__for_update_of_wait__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id FROM t FOR UPDATE OF a, b WAIT 5",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordOf "OF")
    (TableReference
      (Whitespace " ")
      (KeywordA "a"))
    (Comma ",")
    (TableReference
      (Whitespace " ")
      (Identifier "b"))
    (Whitespace " ")
    (KeywordWait "WAIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}
