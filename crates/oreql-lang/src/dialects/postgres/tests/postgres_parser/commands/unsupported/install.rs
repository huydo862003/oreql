use super::*;

/// INSTALL (DuckDB extension command) is not supported in Postgres
#[test]
fn postgres__install__when_used__should_produce_error_node() {
  assert_tree!(
    PostgresDialect,
    "INSTALL my_ext",
    r#"(ErrorNode
  (Identifier "INSTALL")
  (Whitespace " ")
  (Identifier "my_ext"))"#
  );
}
