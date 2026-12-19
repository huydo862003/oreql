use super::*;

#[test]
fn tsql__commands__set_transaction_isolation_level__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET TRANSACTION ISOLATION LEVEL READ UNCOMMITTED",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "ISOLATION")
  (Whitespace " ")
  (Identifier "LEVEL")
  (Whitespace " ")
  (Identifier "READ")
  (Whitespace " ")
  (Identifier "UNCOMMITTED"))"#
  );
}
