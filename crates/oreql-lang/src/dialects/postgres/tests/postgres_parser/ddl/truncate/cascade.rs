use super::*;

/// TRUNCATE table CASCADE
#[test]
fn postgres__truncate__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TRUNCATE t CASCADE",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

/// TRUNCATE table RESTRICT
#[test]
fn postgres__truncate__restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TRUNCATE t RESTRICT",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

/// TRUNCATE multiple tables CASCADE
#[test]
fn postgres__truncate__multiple_tables_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TRUNCATE t, s CASCADE",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Comma ",")
  (TableReference
    (Whitespace " ")
    (Identifier "s"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
