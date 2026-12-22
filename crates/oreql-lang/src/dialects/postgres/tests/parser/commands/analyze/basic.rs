use super::*;

/// ANALYZE with a table name collects statistics for one table
#[test]
fn postgres__analyze__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn postgres__analyze__verbose__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ANALYZE VERBOSE t",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordVerbose "VERBOSE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn postgres__analyze__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ANALYZE myschema.t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t")))"#
  );
}
