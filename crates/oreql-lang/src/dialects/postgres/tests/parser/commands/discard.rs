use super::*;

/// PostgreSQL `DISCARD ALL`: reset session-level state
#[test]
fn postgres__discard__all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DISCARD ALL",
    r#"(DiscardStatement
  (KeywordDiscard "DISCARD")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}
