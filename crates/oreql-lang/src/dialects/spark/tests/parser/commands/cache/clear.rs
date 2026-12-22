use super::*;

/// Spark SQL `CLEAR CACHE`: remove all cached tables from memory
#[test]
fn spark__clear_cache__should_parse() {
  assert_tree!(
    SparkDialect,
    "CLEAR CACHE",
    r#"(ClearCacheStatement
  (KeywordClear "CLEAR")
  (Whitespace " ")
  (KeywordCache "CACHE"))"#
  );
}
