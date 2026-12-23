use super::*;

#[test]
fn base__create_sequence__with_options__should_parse() {
  assert_tree!(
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
fn base__create_sequence__with_start_cache__should_parse() {
  assert_tree!(
    "CREATE SEQUENCE s START WITH 100 CACHE 10 NO CYCLE",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (Whitespace " ")
  (KeywordCache "CACHE")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordCycle "CYCLE"))"#
  );
}
