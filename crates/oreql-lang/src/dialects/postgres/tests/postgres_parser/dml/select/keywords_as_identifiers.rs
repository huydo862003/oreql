use super::*;

#[test]
fn postgres__select__keyword_access_share_as_columns__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT access, share, mode FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordAccess "access")
      (Comma ",")
      (Whitespace " ")
      (KeywordShare "share")
      (Comma ",")
      (Whitespace " ")
      (KeywordMode "mode")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn postgres__select__keyword_transaction_as_table_name__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT work FROM transaction",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordWork "work")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (KeywordTransaction "transaction"))))"#
  );
}

#[test]
fn postgres__select__keyword_nowait_as_alias__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT 1 AS nowait",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordNowait "nowait")))))"#
  );
}
