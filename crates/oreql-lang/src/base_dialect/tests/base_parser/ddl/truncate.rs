use super::*;

#[test]
fn base__truncate__basic__should_parse() {
  assert_tree!(
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn base__truncate__without_table_keyword__should_parse() {
  assert_tree!(
    "TRUNCATE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// TRUNCATE with CASCADE - ISO SQL referential action
#[test]
fn base__truncate__cascade__should_parse() {
  assert_tree!(
    "TRUNCATE TABLE t CASCADE",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

/// TRUNCATE with RESTRICT - ISO SQL referential action
#[test]
fn base__truncate__restrict__should_parse() {
  assert_tree!(
    "TRUNCATE t RESTRICT",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

/// TRUNCATE multiple tables - high-consensus multi-table form
#[test]
fn base__truncate__multiple_tables__should_parse() {
  assert_tree!(
    "TRUNCATE TABLE t, u, v",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Comma ",")
  (Whitespace " ")
  (Identifier "u")
  (Comma ",")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/// TRUNCATE multiple tables with CASCADE
#[test]
fn base__truncate__multiple_tables_cascade__should_parse() {
  assert_tree!(
    "TRUNCATE t, u CASCADE",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (Identifier "t")
  (Comma ",")
  (Whitespace " ")
  (Identifier "u")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

/// TRUNCATE ONLY - non-inheriting truncation
#[test]
fn base__truncate__only__should_parse() {
  assert_tree!(
    "TRUNCATE ONLY t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordOnly "ONLY")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// TRUNCATE IF EXISTS guard clause
#[test]
fn base__truncate__if_exists__should_parse() {
  assert_tree!(
    "TRUNCATE TABLE IF EXISTS t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
