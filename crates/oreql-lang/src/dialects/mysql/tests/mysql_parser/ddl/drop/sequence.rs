use super::*;

/// DROP SEQUENCE removes a sequence
#[test]
fn mysql__drop_sequence__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP SEQUENCE myseq",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq"))"#
  );
}
