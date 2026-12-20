use super::*;

#[test]
fn oracle__alter_sequence__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SEQUENCE seq RENAME TO seq2",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "seq2"))"#
  );
}
