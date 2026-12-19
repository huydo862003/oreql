use super::*;

/// EXPLAIN wrapping an INSERT statement
#[test]
fn sqlite__explain_insert() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN INSERT INTO t VALUES (1)",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (InsertStatement
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (TableReference
        (Whitespace " ")
        (Identifier "t")))
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (RParen ")")))))"#
  );
}
