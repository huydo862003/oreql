use super::*;

#[test]
fn postgres__insert__keywords_as_identifiers__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO exclusive (share, mode) VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordExclusive "exclusive")
    (Whitespace " ")
    (LParen "(")
    (KeywordShare "share")
    (Comma ",")
    (Whitespace " ")
    (KeywordMode "mode")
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
