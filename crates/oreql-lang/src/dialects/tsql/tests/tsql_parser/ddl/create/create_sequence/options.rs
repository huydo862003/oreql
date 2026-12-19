use super::*;

#[test]
fn tsql__create_sequence__as_bigint_with_options__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SEQUENCE dbo.seq_id AS BIGINT START WITH 1 INCREMENT BY 1 CACHE 50",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "seq_id"))
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordBigint "BIGINT"))
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordCache "CACHE")
  (NumberLiteral
    (Whitespace " ")
    (Number "50")))"#
  );
}
