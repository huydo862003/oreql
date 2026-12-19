use super::*;

#[test]
fn oracle__set__variable__should_parse() {
  assert_tree!(
    OracleDialect,
    "SET x = 1",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
