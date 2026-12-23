use super::*;

/// CREATE SEQUENCE with a simple name
#[test]
fn mysql__create_sequence__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE SEQUENCE myseq",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq"))"#
  );
}
