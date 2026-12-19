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
