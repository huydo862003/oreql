use super::*;

/// INSTALL (DuckDB extension command) is not supported in Hive
#[test]
fn hive__install__when_used__should_produce_error_node() {
  assert_tree!(
    HiveDialect,
    "INSTALL my_ext",
    r#"(ErrorNode
  (Identifier "INSTALL")
  (Whitespace " ")
  (Identifier "my_ext"))"#
  );
}
