use super::*;

/// Hive `SHOW COLUMNS FROM t` to list all columns of a table
#[test]
fn hive__commands__show__columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW COLUMNS FROM t",
    "(ShowStatement\n  (KeywordShow \"SHOW\")\n  (Whitespace \" \")\n  (KeywordColumns \"COLUMNS\")\n  (FromClause\n    (Whitespace \" \")\n    (KeywordFrom \"FROM\")\n    (Whitespace \" \")\n    (Identifier \"t\")))"
  );
}
