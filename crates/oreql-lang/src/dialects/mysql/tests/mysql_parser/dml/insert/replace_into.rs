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
