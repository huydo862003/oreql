use super::*;

#[test]
fn base__insert__keyword_cursor_as_table_name() {
  assert_tree!(
    "INSERT INTO cursor (plan) VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (KeywordCursor "cursor"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (KeywordPlan "plan"))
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
