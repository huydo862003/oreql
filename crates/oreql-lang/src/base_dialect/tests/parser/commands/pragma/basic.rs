use super::*;

#[test]
fn base__pragma__with_name__should_parse() {
  assert_tree!(
    "PRAGMA journal_mode",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "journal_mode"))"#
  );
}

#[test]
fn base__pragma__with_value__should_parse() {
  assert_tree!(
    "PRAGMA synchronous = NORMAL",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "synchronous")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (Whitespace " ")
    (Identifier "NORMAL")))"#
  );
}

#[test]
fn base__pragma__table_info__should_parse() {
  assert_tree!(
    "PRAGMA table_info(my_table)",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (CallExpression
    (Whitespace " ")
    (Identifier "table_info")
    (LParen "(")
    (Identifier "my_table")
    (RParen ")")))"#
  );
}
