use super::*;

/// INSERT with function calls in VALUES
#[test]
fn postgres__insert__functions_in_values__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (a, b) VALUES (NOW(), COALESCE(1, 2))",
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
      (CallExpression
        (Identifier "NOW")
        (LParen "(")
        (RParen ")"))
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COALESCE")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))
      (RParen ")"))))"#
  );
}

/// INSERT with DEFAULT as a value
#[test]
fn postgres__insert__default_value__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (id) VALUES (DEFAULT)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (KeywordDefault "DEFAULT")
      (RParen ")"))))"#
  );
}

#[test]
fn postgres__insert__functions_in_values_uuid__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (id) VALUES (gen_random_uuid())",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (CallExpression
        (Identifier "gen_random_uuid")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}
