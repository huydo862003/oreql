use super::*;

#[test]
fn postgres__create_index__opclass_collate_nulls_order__should_parse() {
  assert_tree!(
    PostgresDialect,
    r#"CREATE INDEX idx_opclass ON t (name COLLATE "C" text_pattern_ops DESC NULLS LAST)"#,
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_opclass")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (BinaryExpression
      (Identifier "name")
      (Operator
        (Whitespace " ")
        (KeywordCollate "COLLATE"))
      (Whitespace " ")
      (Identifier "\"C\""))
    (Whitespace " ")
    (Identifier "text_pattern_ops")
    (Whitespace " ")
    (KeywordDesc "DESC")
    (Whitespace " ")
    (KeywordNulls "NULLS")
    (Whitespace " ")
    (KeywordLast "LAST"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_index__only_partitioned__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx_only ON ONLY partitioned_t (id)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_only")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordOnly "ONLY")
  (TableReference
    (Whitespace " ")
    (Identifier "partitioned_t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "id"))
  (RParen ")"))"#
  );
}
