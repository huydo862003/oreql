use super::*;

#[test]
fn base__set__with_session_variable__should_parse() {
  assert_tree!(
    "SET search_path = public",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "public"))"#
  );
}
