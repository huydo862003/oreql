use super::*;

/// INSTALL (DuckDB extension command) is not supported in Redshift
#[test]
fn redshift__install__when_used__should_produce_error_node() {
  assert_tree!(
    RedshiftDialect,
    "INSTALL spatial",
    r#"(ErrorNode
  (Identifier "INSTALL")
  (Whitespace " ")
  (Identifier "spatial"))"#
  );
}
