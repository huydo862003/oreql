use super::*;

#[test]
fn hive__select__tablesample__bytes__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t TABLESAMPLE(100M)",
    r#"(ErrorNode
  (RParen ")"))"#
  );
}
