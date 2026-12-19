use super::*;

#[test]
fn tsql__commands__create_broker_priority__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE BROKER PRIORITY bp1 FOR CONVERSATION SET (PRIORITY_LEVEL = 8)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordBroker "BROKER")
  (Whitespace " ")
  (Identifier "PRIORITY")
  (Whitespace " ")
  (Identifier "bp1")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordConversation "CONVERSATION")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (LParen "(")
  (BinaryExpression
    (Identifier "PRIORITY_LEVEL")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (NumberLiteral
      (Whitespace " ")
      (Number "8")))
  (RParen ")"))"#
  );
}
