use super::*;

#[test]
fn oracle__drop_sequence__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP SEQUENCE seq1",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "seq1")))"#
  );
}
