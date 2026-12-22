use super::*;

#[test]
fn duckdb__insert__or_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT OR REPLACE INTO t VALUES (1, 'a')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))))"#
  );
}

#[test]
fn duckdb__insert__or_ignore__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT OR IGNORE INTO t VALUES (1, 'a')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))))"#
  );
}
