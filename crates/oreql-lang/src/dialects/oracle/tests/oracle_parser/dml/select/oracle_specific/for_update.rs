use super::*;

/// Oracle FOR UPDATE OF col WAIT n
#[test]
fn oracle__select__for_update_wait__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM emp FOR UPDATE OF sal WAIT 5",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "emp"))))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordOf "OF")
    (TableReference
      (Whitespace " ")
      (Identifier "sal"))
    (Whitespace " ")
    (KeywordWait "WAIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}
