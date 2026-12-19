use super::*;

/// DROP SEQUENCE removes a sequence
#[test]
fn mysql__drop_sequence__basic() {
  assert_tree!(
    MysqlDialect,
    "DROP SEQUENCE myseq",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "myseq")))"#
  );
}
