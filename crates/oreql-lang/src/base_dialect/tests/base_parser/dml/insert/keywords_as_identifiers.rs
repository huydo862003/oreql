use super::*;

#[test]
fn base__insert__keyword_cursor_as_table_name__should_parse() {
  assert_tree!(
    "INSERT INTO cursor (plan) VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordCursor "cursor")
    (Whitespace " ")
    (LParen "(")
    (KeywordPlan "plan")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}
