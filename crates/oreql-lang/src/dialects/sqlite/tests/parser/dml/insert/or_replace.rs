use super::*;

/// INSERT OR REPLACE with conflict resolution
#[test]
fn sqlite__insert__or_replace__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT OR REPLACE INTO t VALUES (1)",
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
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}

/* INSERT OR IGNORE */

/// INSERT OR IGNORE with conflict resolution
#[test]
fn sqlite__insert__or_ignore__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT OR IGNORE INTO t VALUES (1)",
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
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}

/* INSERT OR ABORT */
