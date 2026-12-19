use super::*;

#[test]
fn tsql__commands__set_nocount_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET NOCOUNT ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNocount "NOCOUNT")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}
