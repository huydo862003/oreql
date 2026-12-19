use super::*;

#[test]
fn postgres__select__fetch_first_with_ties__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT id FROM t ORDER BY score DESC FETCH FIRST 5 ROWS WITH TIES",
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
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "score")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC"))))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordTies "TIES")))"#
  );
}

#[test]
fn postgres__select__for_update_skip_locked__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT id FROM t FOR UPDATE SKIP LOCKED",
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
    (Identifier "SKIP")
    (Whitespace " ")
    (Identifier "LOCKED")))"#
  );
}

#[test]
fn postgres__select__for_share_nowait__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT id FROM t FOR SHARE NOWAIT",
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
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordNowait "NOWAIT")))"#
  );
}
