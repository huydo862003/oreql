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
  (Whitespace " ")
  (Identifier "s")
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

#[test]
fn postgres__create_sequence__options_cycle__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SEQUENCE seq INCREMENT BY 2 START WITH 1 CYCLE",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordCycle "CYCLE"))"#
  );
}

#[test]
fn postgres__create_sequence__options_minmax__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SEQUENCE seq MINVALUE 1 MAXVALUE 1000 NO CYCLE",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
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
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordCycle "CYCLE"))"#
  );
}
