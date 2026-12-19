use super::*;

#[test]
fn postgres__insert__keywords_as_identifiers() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO exclusive (share, mode) VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (KeywordExclusive "exclusive"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (KeywordShare "share"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (KeywordMode "mode"))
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
