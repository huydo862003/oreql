use super::*;

#[test]
fn base__create_index__with_multi_column__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (a, b, c)",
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
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "c"))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__multi_col_desc__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (a DESC, b ASC)",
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
    (Identifier "a")
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__multi_col_three__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (x, y, z)",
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
    (Identifier "x"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "y"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "z"))
  (RParen ")"))"#
  );
}
