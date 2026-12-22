use super::*;

#[test]
fn base__create_index__with_if_not_exists__should_parse() {
  assert_tree!(
    "CREATE INDEX IF NOT EXISTS idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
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
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__if_not_exists_multi_col__should_parse() {
  assert_tree!(
    "CREATE INDEX IF NOT EXISTS idx_name ON t (last_name, first_name)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "idx_name")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "last_name"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "first_name"))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__if_not_exists_unique__should_parse() {
  assert_tree!(
    "CREATE UNIQUE INDEX IF NOT EXISTS idx_email ON users (email)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "idx_email")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "users")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "email"))
  (RParen ")"))"#
  );
}
