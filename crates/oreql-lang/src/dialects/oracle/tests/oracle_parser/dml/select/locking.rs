use super::*;

#[test]
fn oracle__select__for_update_of_wait__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id FROM t FOR UPDATE OF a, b WAIT 5",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (KeywordA "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordWait "WAIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}
