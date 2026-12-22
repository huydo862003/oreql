use super::*;

/// Spark `CACHE TABLE t` for caching a table in memory
#[test]
fn spark__commands__cache__table__should_parse() {
  assert_tree!(
    SparkDialect,
    "CACHE TABLE t",
    "(CacheStatement\n  (KeywordCache \"CACHE\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"t\"))"
  );
}
