use super::*;

#[test]
fn tsql__commands__end_conversation_with_cleanup__should_parse() {
  assert_tree!(
    TsqlDialect,
    "END CONVERSATION @h WITH CLEANUP",
    r#"(EndConversationStatement
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordConversation "CONVERSATION")
  (PositionalParameter
    (Whitespace " ")
    (Parameter "@h"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "CLEANUP")))"#
  );
}

#[test]
fn tsql__commands__service_broker__end_conversation__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "END CONVERSATION @handle",
    r#"(EndConversationStatement
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordConversation "CONVERSATION")
  (PositionalParameter
    (Whitespace " ")
    (Parameter "@handle")))"#
  );
}

#[test]
fn tsql__commands__service_broker__end_conversation__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "END CONVERSATION @handle WITH ERROR = 500 DESCRIPTION = N'Error occurred'",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "DESCRIPTION")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (NationalString "N'Error occurred'"))"#
  );
}
