use super::*;

/// Hive `SHOW PARTITIONS t` to list all partitions of a table
#[test]
fn hive__commands__show__partitions__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW PARTITIONS t",
    "(ShowStatement\n  (KeywordShow \"SHOW\")\n  (Whitespace \" \")\n  (KeywordPartitions \"PARTITIONS\")\n  (Whitespace \" \")\n  (Identifier \"t\"))"
  );
}
