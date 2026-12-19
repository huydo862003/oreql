use super::*;

#[test]
fn oracle__begin__should_parse() {
  assert_tree!(
    OracleDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}
