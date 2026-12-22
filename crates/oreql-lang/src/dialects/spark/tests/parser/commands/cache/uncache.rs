use super::*;

/// Spark `UNCACHE TABLE t` for removing cached table
#[test]
fn spark__commands__uncache__table__should_parse() {
  assert_tree!(
    SparkDialect,
    "UNCACHE TABLE t",
    "(UncacheStatement\n  (KeywordUncache \"UNCACHE\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"t\"))"
  );
}
