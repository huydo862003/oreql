use super::*;

/// CREATE SEQUENCE with a simple name
#[test]
fn mysql__create_sequence__basic() {
  assert_tree!(
    MysqlDialect,
    "CREATE SEQUENCE myseq",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "myseq")))"#
  );
}
