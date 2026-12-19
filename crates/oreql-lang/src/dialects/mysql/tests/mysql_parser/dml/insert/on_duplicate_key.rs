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
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name"))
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
