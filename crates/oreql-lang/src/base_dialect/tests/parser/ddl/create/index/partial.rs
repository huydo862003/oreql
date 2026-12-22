use super::*;

#[test]
fn base__create_index__with_where_clause__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (a) WHERE a IS NOT NULL",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (IsExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordIs "IS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

#[test]
fn base__create_index__partial_complex__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON orders (total) WHERE status = 'active'",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "orders")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "total"))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "status")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'active'")))))"#
  );
}
