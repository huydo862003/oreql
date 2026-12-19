use super::*;

#[test]
fn postgres__create_index__with_storage_params_tablespace__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx_t_a ON t (a) WITH (fillfactor = 70) TABLESPACE fast_ssd",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_t_a")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (Identifier "fillfactor")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "70"))
  (RParen ")")
  (Whitespace " ")
  (KeywordTablespace "TABLESPACE")
  (Whitespace " ")
  (Identifier "fast_ssd"))"#
  );
}
