use super::*;

/// Hive CREATE VIEW basic
#[test]
fn hive__create_view__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE VIEW v AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Hive CREATE OR REPLACE VIEW
#[test]
fn hive__create_view__or_replace__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE OR REPLACE VIEW v AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Hive CREATE VIEW with COMMENT and TBLPROPERTIES
#[test]
fn hive__create_view__comment_tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE VIEW v COMMENT 'my view' TBLPROPERTIES ('key'='val') AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'my view'")))
  (Whitespace " ")
  (KeywordTblproperties "TBLPROPERTIES")
  (Whitespace " ")
  (LParen "(")
  (BinaryExpression
    (StringLiteral
      (String "'key'"))
    (Operator
      (Eq "="))
    (StringLiteral
      (String "'val'")))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Hive DROP VIEW
#[test]
fn hive__drop_view__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/// Hive DROP VIEW IF EXISTS
#[test]
fn hive__drop_view__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP VIEW IF EXISTS v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v"))"#
  );
}
