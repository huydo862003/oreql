use super::*;

#[test]
fn mysql__insert__replace_into__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPLACE INTO users (id, name) VALUES (1, 'alice')",
    r#"(InsertStatement
  (KeywordReplace "REPLACE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "users")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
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
        (String "'alice'"))
      (RParen ")"))))"#
  );
}

#[test]
fn mysql__insert__replace_into__select__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPLACE INTO t (id, name) SELECT id, name FROM src",
    r#"(InsertStatement
  (KeywordReplace "REPLACE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")
        (Comma ",")
        (Whitespace " ")
        (Identifier "name")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

#[test]
fn mysql__insert__replace__no_into__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPLACE t (id, name) VALUES (1, 'alice')",
    r#"(ErrorNode
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name")
  (RParen ")")
  (Whitespace " ")
  (KeywordValues "VALUES")
  (Whitespace " ")
  (LParen "(")
  (Number "1")
  (Comma ",")
  (Whitespace " ")
  (String "'alice'")
  (RParen ")"))"#
  );
}
