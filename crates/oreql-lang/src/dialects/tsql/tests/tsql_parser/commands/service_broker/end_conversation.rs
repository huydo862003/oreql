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
