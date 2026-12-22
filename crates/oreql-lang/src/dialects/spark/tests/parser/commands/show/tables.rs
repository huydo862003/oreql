use super::*;

/// Spark `SHOW TABLES` to list tables in current database
#[test]
fn spark__commands__show__tables__should_parse() {
  assert_tree!(
    SparkDialect,
    "SHOW TABLES",
    "(ShowStatement\n  (KeywordShow \"SHOW\")\n  (Whitespace \" \")\n  (Identifier \"TABLES\"))"
  );
}
