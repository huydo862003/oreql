use super::*;

#[test]
fn sqlite__insert__keywords_as_identifiers() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO cursor (plan, query) VALUES (1, 2)",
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
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (KeywordQuery "query"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}
