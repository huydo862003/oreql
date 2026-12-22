use super::*;

/// SET TIME ZONE - ISO SQL session context
#[test]
fn base__set__time_zone_string__should_parse() {
  assert_tree!(
    "SET TIME ZONE 'UTC'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTime "TIME")
  (Whitespace " ")
  (KeywordZone "ZONE")
  (StringLiteral
    (Whitespace " ")
    (String "'UTC'")))"#
  );
}

/// SET TIME ZONE LOCAL - ISO SQL session context
#[test]
fn base__set__time_zone_local__should_parse() {
  assert_tree!(
    "SET TIME ZONE LOCAL",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTime "TIME")
  (Whitespace " ")
  (KeywordZone "ZONE")
  (Whitespace " ")
  (KeywordLocal "LOCAL"))"#
  );
}
