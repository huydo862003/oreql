use super::*;

#[test]
fn postgres__select__keyword_access_share_as_columns() {
  assert_tree!(
    PostgresDialect,
    "SELECT access, share, mode FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordAccess "access")
    (Comma ",")
    (Whitespace " ")
    (KeywordShare "share")
    (Comma ",")
    (Whitespace " ")
    (KeywordMode "mode"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn postgres__select__keyword_transaction_as_table_name() {
  assert_tree!(
    PostgresDialect,
    "SELECT work FROM transaction",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordWork "work"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (KeywordTransaction "transaction")))))"#
  );
}

#[test]
fn postgres__select__keyword_nowait_as_alias() {
  assert_tree!(
    PostgresDialect,
    "SELECT 1 AS nowait",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordNowait "nowait"))))"#
  );
}
