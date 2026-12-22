use super::*;

/// Spark `SHOW DATABASES` to list all databases
#[test]
fn spark__commands__show__databases__should_parse() {
  assert_tree!(
    SparkDialect,
    "SHOW DATABASES",
    "(ShowStatement\n  (KeywordShow \"SHOW\")\n  (Whitespace \" \")\n  (Identifier \"DATABASES\"))"
  );
}
