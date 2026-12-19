use super::*;

#[test]
fn oracle__flashback_table__to_before_drop__should_parse() {
  assert_tree!(
    OracleDialect,
    "FLASHBACK TABLE emp TO BEFORE DROP",
    r#"(FlashbackStatement
  (KeywordFlashback "FLASHBACK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordBefore "BEFORE")
  (Whitespace " ")
  (KeywordDrop "DROP"))"#
  );
}
