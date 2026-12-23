use super::*;

/// Basic INSERT with column list and VALUES
#[test]
fn postgres__insert__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (a, b) VALUES (1, 'text')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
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
      (StringLiteral
        (Whitespace " ")
        (String "'text'"))
      (RParen ")"))))"#
  );
}

/// INSERT without column list
#[test]
fn postgres__insert__without_column_list__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t VALUES (1, 'text')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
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
        (String "'text'"))
      (RParen ")"))))"#
  );
}
