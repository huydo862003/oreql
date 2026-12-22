use super::*;

#[test]
fn tsql__drop_sequence__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP SEQUENCE myseq",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq"))"#
  );
}
