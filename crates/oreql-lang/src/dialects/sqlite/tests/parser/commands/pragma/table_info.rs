use super::*;

#[test]
fn sqlite__pragma__index_list__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA index_list('users')",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (CallExpression
    (Whitespace " ")
    (Identifier "index_list")
    (LParen "(")
    (StringLiteral
      (String "'users'"))
    (RParen ")")))"#
  );
}

#[test]
fn sqlite__pragma__integrity_check__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA integrity_check",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "integrity_check"))"#
  );
}
