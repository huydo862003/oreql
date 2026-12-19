use super::*;

#[test]
fn tsql__commands__begin_dialog_conversation__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BEGIN DIALOG CONVERSATION @h FROM SERVICE s1 TO SERVICE 's2' ON CONTRACT c1",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordDialog "DIALOG")
  (Whitespace " ")
  (KeywordConversation "CONVERSATION")
  (PositionalParameter
    (Whitespace " ")
    (Parameter "@h"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordService "SERVICE")
  (Whitespace " ")
  (Identifier "s1")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordService "SERVICE")
  (StringLiteral
    (Whitespace " ")
    (String "'s2'"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordContract "CONTRACT")
  (Whitespace " ")
  (Identifier "c1"))"#
  );
}
