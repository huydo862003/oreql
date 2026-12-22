use super::*;

#[test]
fn tsql__commands__create_message_type__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE MESSAGE TYPE [m1] VALIDATION = WELL_FORMED_XML",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMessage "MESSAGE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "[m1]")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "VALIDATION")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (Whitespace " ")
    (Identifier "WELL_FORMED_XML")))"#
  );
}

#[test]
fn tsql__commands__create_contract__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CONTRACT [c1] ([m1] SENT BY INITIATOR)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordContract "CONTRACT")
  (Whitespace " ")
  (Identifier "[c1]")
  (Whitespace " ")
  (LParen "(")
  (Identifier "[m1]")
  (Whitespace " ")
  (Identifier "SENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (Identifier "INITIATOR")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__commands__service_broker__create_contract_message__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE MESSAGE TYPE [RequestMsg] VALIDATION = NONE",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMessage "MESSAGE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "[RequestMsg]")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "VALIDATION")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (Whitespace " ")
    (Identifier "NONE")))"#
  );
}
