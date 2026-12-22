use super::*;

/// CREATE COLLATION - ISO SQL collation definition
#[test]
fn base__create_collation__basic__should_parse() {
  assert_tree!(
    "CREATE COLLATION my_col FOR utf8 FROM base_col",
    r#"(CreateCollationStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCollation "COLLATION")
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
fn base__create_collation__other__should_parse() {
  assert_tree!(
    "CREATE COLLATION my_collation FOR CHARACTER SET latin1",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordCharacterSet "CHARACTER SET")
  (Whitespace " ")
  (Identifier "latin1"))"#
  );
}

#[test]
fn base__create_collation__simple__should_parse() {
  assert_tree!(
    "CREATE COLLATION case_insensitive",
    r#"(CreateCollationStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCollation "COLLATION")
  (Whitespace " ")
  (Identifier "case_insensitive"))"#
  );
}
