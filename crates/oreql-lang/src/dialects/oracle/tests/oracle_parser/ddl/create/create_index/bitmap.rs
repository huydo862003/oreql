use super::*;

#[test]
fn oracle__create_index__bitmap__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE BITMAP INDEX idx_status ON t (status)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordBitmap "BITMAP"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_status")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "status"))
  (RParen ")"))"#
  );
}
