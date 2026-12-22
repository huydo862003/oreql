use super::*;

/// Spark `SHOW COLUMNS FROM t` to list all columns
#[test]
fn spark__commands__show__columns__should_parse() {
  assert_tree!(
    SparkDialect,
    "SHOW COLUMNS FROM t",
    "(ShowStatement\n  (KeywordShow \"SHOW\")\n  (Whitespace \" \")\n  (KeywordColumns \"COLUMNS\")\n  (FromClause\n    (Whitespace \" \")\n    (KeywordFrom \"FROM\")\n    (Whitespace \" \")\n    (Identifier \"t\")))"
  );
}
