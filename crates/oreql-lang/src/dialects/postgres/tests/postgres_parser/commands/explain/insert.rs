use super::*;

/// EXPLAIN with an INSERT statement
#[test]
fn postgres__explain__insert__should_parse() {
  assert_tree!(
    PostgresDialect,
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
