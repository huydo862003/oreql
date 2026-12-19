use super::*;

#[test]
fn mysql__create_index__invisible_comment_algorithm_lock__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX idx_inv ON t (a) INVISIBLE COMMENT 'temp' ALGORITHM = INPLACE LOCK = NONE",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_inv")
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
  (KeywordInvisible "INVISIBLE")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'temp'")))
  (Whitespace " ")
  (KeywordAlgorithm "ALGORITHM")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "INPLACE")
  (Whitespace " ")
  (KeywordLock "LOCK")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "NONE"))"#
  );
}

#[test]
fn mysql__create_index__composite_prefix__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX idx_comp_prefix ON t (last_name(10), first_name(10))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_comp_prefix")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (CallExpression
      (Identifier "last_name")
      (LParen "(")
      (NumberLiteral
        (Number "10"))
      (RParen ")")))
  (Comma ",")
  (OrderedExpression
    (CallExpression
      (Whitespace " ")
      (Identifier "first_name")
      (LParen "(")
      (NumberLiteral
        (Number "10"))
      (RParen ")")))
  (RParen ")"))"#
  );
}
