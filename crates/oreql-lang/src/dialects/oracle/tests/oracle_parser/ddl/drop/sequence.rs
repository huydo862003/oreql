use super::*;

#[test]
fn oracle__drop_sequence__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP SEQUENCE seq1",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1"))"#
  );
}
