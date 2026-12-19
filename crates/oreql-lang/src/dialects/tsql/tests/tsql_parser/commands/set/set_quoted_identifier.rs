use super::*;

#[test]
fn tsql__commands__set_quoted_identifier_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET QUOTED_IDENTIFIER ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordQuotedIdentifier "QUOTED_IDENTIFIER")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}

#[test]
fn tsql__commands__set_nocount_off__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET NOCOUNT OFF",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNocount "NOCOUNT")
  (Whitespace " ")
  (Identifier "OFF"))"#
  );
}
