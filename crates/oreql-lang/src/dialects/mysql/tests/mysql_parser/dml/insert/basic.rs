use super::*;

/// INSERT INTO with VALUES clause
#[test]
fn mysql__insert__values() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t VALUES (1, 2)",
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
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}

/// INSERT INTO with column list
#[test]
fn mysql__insert__with_column_list() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (a, b) VALUES (1, 2)",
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
      (RParen ")"))))"#
  );
}

/// ON DUPLICATE KEY UPDATE clause
#[test]
fn mysql__insert__on_duplicate_key_update() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (a) VALUES (1) ON DUPLICATE KEY UPDATE a = 2",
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
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

#[test]
fn mysql__insert__ignore__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT IGNORE INTO t (a) VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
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
      (RParen ")"))))"#
  );
}
