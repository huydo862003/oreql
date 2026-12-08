use super::*;

/// REPLACE INTO as an alias for INSERT OR REPLACE
#[test]
fn replace_into() {
  assert_tree!(
    SqliteDialect,
    "REPLACE INTO t VALUES (1)",
    r#"(InsertStatement
  (KeywordReplace "REPLACE")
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
      (RParen ")"))))"#
  );
}
