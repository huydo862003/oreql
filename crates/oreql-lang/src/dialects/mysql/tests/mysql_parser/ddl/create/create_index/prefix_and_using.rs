use super::*;

#[test]
fn mysql__create_index__prefix_and_using_btree__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX idx_name_prefix ON t (name(20)) USING BTREE",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_name_prefix")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (CallExpression
      (Identifier "name")
      (LParen "(")
      (NumberLiteral
        (Number "20"))
      (RParen ")")))
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "BTREE"))"#
  );
}
