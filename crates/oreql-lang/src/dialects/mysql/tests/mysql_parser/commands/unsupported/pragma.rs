use super::*;

/// PRAGMA is not supported in MySQL
#[test]
fn mysql__pragma__when_used__should_produce_error_node() {
  assert_tree!(
    MysqlDialect,
    "PRAGMA table_info(t)",
    r#"(ErrorNode
  (Identifier "PRAGMA")
  (Whitespace " ")
  (Identifier "table_info")
  (LParen "(")
  (Identifier "t")
  (RParen ")"))"#
  );
}
