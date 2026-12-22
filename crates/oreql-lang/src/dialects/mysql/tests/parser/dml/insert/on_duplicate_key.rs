use super::*;

/// INSERT with ON DUPLICATE KEY UPDATE
#[test]
fn mysql__insert__on_duplicate_key_update__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (id, name) VALUES (1, 'a') ON DUPLICATE KEY UPDATE name = 'b'",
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
        (String "'a'"))
      (RParen ")")))
  (OnDuplicateKeyClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordDuplicate "DUPLICATE")
    (Whitespace " ")
    (KeywordKey "KEY")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (BinaryExpression
        (Whitespace " ")
        (Identifier "name")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'b'"))))))"#
  );
}

#[test]
fn mysql__insert__on_duplicate_key_multi__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (a, b) VALUES (1, 2) ON DUPLICATE KEY UPDATE a = VALUES(a), b = VALUES(b)",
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
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")")))
  (OnDuplicateKeyClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordDuplicate "DUPLICATE")
    (Whitespace " ")
    (KeywordKey "KEY")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "=")))))
  (ErrorNode
    (Whitespace " ")
    (KeywordValues "VALUES")
    (LParen "(")
    (Identifier "a")
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (LParen "(")
    (Identifier "b")
    (RParen ")")))"#
  );
}

#[test]
fn mysql__insert__on_duplicate_key_expr__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (a) VALUES (1) ON DUPLICATE KEY UPDATE a = a + 1",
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
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (OnDuplicateKeyClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordDuplicate "DUPLICATE")
    (Whitespace " ")
    (KeywordKey "KEY")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (BinaryExpression
          (Whitespace " ")
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Plus "+"))
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))))))"#
  );
}
