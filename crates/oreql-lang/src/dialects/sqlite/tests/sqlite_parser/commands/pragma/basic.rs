use super::*;

#[test]
fn sqlite__pragma_table_info__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA table_info('users')",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (CallExpression
    (Whitespace " ")
    (Identifier "table_info")
    (LParen "(")
    (StringLiteral
      (String "'users'"))
    (RParen ")")))"#
  );
}
