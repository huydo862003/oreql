use super::*;

#[test]
fn redshift__reset__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "RESET search_path",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}

#[test]
fn redshift__reset__all__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "RESET ALL",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}

#[test]
fn redshift__reset__query_group__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "RESET query_group",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (Identifier "query_group"))"#
  );
}
