use super::*;

/// Hive `DESCRIBE EXTENDED t` to show extended table info
#[test]
fn hive__commands__describe__extended__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE EXTENDED t",
    "(DescribeStatement\n  (KeywordDescribe \"DESCRIBE\")\n  (Whitespace \" \")\n  (KeywordExtended \"EXTENDED\")\n  (Whitespace \" \")\n  (Identifier \"t\"))"
  );
}
