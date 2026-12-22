use super::*;

/// INSERT with function calls in VALUES
#[test]
fn mysql__insert__functions_in_values__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (a, b) VALUES (NOW(), UUID())",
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
        (KeywordUuid "UUID")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}

#[test]
fn mysql__insert__functions_in_values_now__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (created_at) VALUES (NOW())",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "created_at")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (CallExpression
        (Identifier "NOW")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}

#[test]
fn mysql__insert__functions_in_values_uuid__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (id) VALUES (UUID())",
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
        (KeywordUuid "UUID")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}
