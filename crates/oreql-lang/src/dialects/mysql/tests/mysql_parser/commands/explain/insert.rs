use super::*;

#[test]
fn mysql__explain_insert__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN INSERT INTO users (id) VALUES (1)",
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
        (Identifier "users"))
      (Whitespace " ")
      (LParen "(")
      (ColumnReference
        (Identifier "id"))
      (RParen ")"))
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
