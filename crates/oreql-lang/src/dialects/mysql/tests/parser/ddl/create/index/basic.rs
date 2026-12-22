use super::*;

/// MySQL CREATE INDEX basic
#[test]
fn mysql__create_index__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
}

/// MySQL CREATE UNIQUE INDEX
#[test]
fn mysql__create_index__unique__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE UNIQUE INDEX idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
}

/// MySQL CREATE FULLTEXT INDEX for full-text search
#[test]
fn mysql__create_index__fulltext__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE FULLTEXT INDEX idx ON t (body)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordFulltext "FULLTEXT"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "body"))
  (RParen ")"))"#
  );
}

/// MySQL CREATE SPATIAL INDEX for geometry columns
#[test]
fn mysql__create_index__spatial__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE SPATIAL INDEX idx ON t (loc)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordSpatial "SPATIAL"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "loc"))
  (RParen ")"))"#
  );
}

/// MySQL CREATE INDEX with USING BTREE specifying index type
#[test]
fn mysql__create_index__using_btree__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX idx ON t (col) USING BTREE",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "BTREE"))"#
  );
}

/// MySQL CREATE INDEX with COMMENT, ALGORITHM, and LOCK post-body options
#[test]
fn mysql__create_index__with_options__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX idx ON t (col) COMMENT 'idx comment' ALGORITHM = INPLACE LOCK = NONE",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'idx comment'")))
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

/// MySQL DROP INDEX requires ON table clause
#[test]
fn mysql__drop_index__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP INDEX idx ON t",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
