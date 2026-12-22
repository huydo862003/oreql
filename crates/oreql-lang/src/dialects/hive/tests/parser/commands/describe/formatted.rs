use super::*;

/// Hive `DESCRIBE FORMATTED t` to show detailed table info in formatted output
#[test]
fn hive__commands__describe__formatted__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE FORMATTED t",
    "(DescribeStatement\n  (KeywordDescribe \"DESCRIBE\")\n  (Whitespace \" \")\n  (KeywordFormatted \"FORMATTED\")\n  (Whitespace \" \")\n  (Identifier \"t\"))"
  );
}
