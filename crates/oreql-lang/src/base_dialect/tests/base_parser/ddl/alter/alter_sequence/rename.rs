use super::*;

#[test]
fn base__alter_sequence__rename__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq RENAME TO newseq",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "myseq"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "newseq")))"#
  );
}
