use super::*;

#[test]
fn oracle__create_index__unique__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE UNIQUE INDEX idx_email ON t (email)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_email")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "email"))
  (RParen ")"))"#
  );
}
