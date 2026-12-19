use super::*;

#[test]
fn base__create_sequence__with_start_value__should_parse() {
  assert_tree!(
    "CREATE SEQUENCE s START WITH 1",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "s"))
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
