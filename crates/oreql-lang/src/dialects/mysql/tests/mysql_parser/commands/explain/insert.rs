use super::*;

#[test]
fn mysql__explain__insert__should_parse() {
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
      (Whitespace " ")
      (Identifier "users")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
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
