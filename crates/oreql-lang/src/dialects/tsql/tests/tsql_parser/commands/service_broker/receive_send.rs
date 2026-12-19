use super::*;

#[test]
fn tsql__commands__send_on_conversation__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SEND ON CONVERSATION @h MESSAGE TYPE [m1] ('hello')",
    r#"(SendStatement
  (KeywordSend "SEND")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordConversation "CONVERSATION")
  (PositionalParameter
    (Whitespace " ")
    (Parameter "@h"))
  (Whitespace " ")
  (KeywordMessage "MESSAGE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "[m1]")
  (Whitespace " ")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__commands__receive_top_from_queue__should_parse() {
  assert_tree!(
    TsqlDialect,
    "RECEIVE TOP (1) message_body FROM q1",
    r#"(ReceiveStatement
  (KeywordReceive "RECEIVE")
  (TopClause
    (Whitespace " ")
    (KeywordTop "TOP")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (Whitespace " ")
  (Identifier "message_body")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (TableReference
    (Whitespace " ")
    (Identifier "q1")))"#
  );
}
