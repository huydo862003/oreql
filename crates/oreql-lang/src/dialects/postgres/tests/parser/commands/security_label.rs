use super::*;

/// PostgreSQL `SECURITY LABEL FOR provider ON TABLE t IS 'label'`: assign security label
#[test]
fn postgres__security_label__table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SECURITY LABEL FOR provider ON TABLE t IS 'label'",
    r#"(SecurityLabelStatement
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (KeywordLabel "LABEL")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "provider")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'label'")))"#
  );
}
