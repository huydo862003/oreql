use super::*;

/// CREATE SEQUENCE with INCREMENT BY, MINVALUE, MAXVALUE and CYCLE
#[test]
fn postgres__create_sequence__with_options__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SEQUENCE s INCREMENT BY 1 MINVALUE 1 MAXVALUE 1000 CYCLE",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "s"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordMinvalue "MINVALUE")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordMaxvalue "MAXVALUE")
  (NumberLiteral
    (Whitespace " ")
    (Number "1000"))
  (Whitespace " ")
  (KeywordCycle "CYCLE"))"#
  );
}
