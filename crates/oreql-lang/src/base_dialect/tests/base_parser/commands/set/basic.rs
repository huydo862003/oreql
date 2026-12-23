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

#[test]
fn base__set__to_keyword__should_parse() {
  assert_tree!(
    "SET timezone TO 'UTC'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "timezone")
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'UTC'")))"#
  );
}

#[test]
fn base__set__local__should_parse() {
  assert_tree!(
    "SET LOCAL work_mem = '64MB'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (Whitespace " ")
  (Identifier "work_mem")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'64MB'")))"#
  );
}
