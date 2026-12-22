use super::*;

/// CREATE COLLATION - ISO SQL collation definition
#[test]
fn postgres__create_collation__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE COLLATION my_col FOR utf8 FROM base_col",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "COLLATION")
  (Whitespace " ")
  (Identifier "my_col")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "utf8")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "base_col"))"#
  );
}

#[test]
fn postgres__create_collation__other__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE COLLATION my_collation FOR CHARACTER SET latin1",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordCharacterSet "CHARACTER SET")
  (Whitespace " ")
  (Identifier "latin1"))"#
  );
}

#[test]
fn postgres__create_collation__simple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE COLLATION case_insensitive",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "COLLATION")
  (Whitespace " ")
  (Identifier "case_insensitive"))"#
  );
}
