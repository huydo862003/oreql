use super::*;

/// REPLACE INTO is an alias for INSERT OR REPLACE with positional VALUES
#[test]
fn sqlite__replace_statement__without_column_list__should_parse() {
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
