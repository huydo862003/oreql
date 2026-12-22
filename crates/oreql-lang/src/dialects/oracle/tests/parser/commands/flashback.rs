use super::*;

/// Oracle FLASHBACK TABLE restores a dropped table from the recycle bin
#[test]
fn oracle__flashback__table_to_before_drop__should_parse() {
  assert_tree!(
    OracleDialect,
    "FLASHBACK TABLE t TO BEFORE DROP",
    r#"(FlashbackStatement
  (KeywordFlashback "FLASHBACK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordBefore "BEFORE")
  (Whitespace " ")
  (KeywordDrop "DROP"))"#
  );
}
