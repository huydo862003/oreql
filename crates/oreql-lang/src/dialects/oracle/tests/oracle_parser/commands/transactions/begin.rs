use super::*;

#[test]
fn oracle__transaction__begin__should_parse() {
  assert_tree!(
    OracleDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}
