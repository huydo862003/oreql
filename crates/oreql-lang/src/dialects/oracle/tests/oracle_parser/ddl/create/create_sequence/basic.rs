use super::*;

#[test]
fn oracle__create_sequence__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE SEQUENCE seq1",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "seq1")))"#
  );
}
