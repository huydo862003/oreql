use super::*;

#[test]
fn redshift__commands__analyze__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
