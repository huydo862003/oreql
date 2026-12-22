use super::*;

/// Redshift SET TIME ZONE sets the session timezone
#[test]
fn redshift__set__time_zone__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET TIME ZONE 'UTC'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTimeZone "TIME ZONE")
  (StringLiteral
    (Whitespace " ")
    (String "'UTC'")))"#
  );
}
