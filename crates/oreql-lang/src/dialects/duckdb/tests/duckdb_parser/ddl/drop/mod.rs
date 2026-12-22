use super::*;

#[test]
fn duckdb__drop__table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn duckdb__drop__table_if_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE IF EXISTS t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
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

#[test]
fn duckdb__drop__view__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

#[test]
fn duckdb__drop__index__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP INDEX idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

#[test]
fn duckdb__drop__sequence__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP SEQUENCE s",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

#[test]
fn duckdb__drop__schema__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP SCHEMA s",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

#[test]
fn duckdb__drop__type__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TYPE my_type",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "my_type"))"#
  );
}

#[test]
fn duckdb__drop__macro__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP MACRO my_fn",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (KeywordMacro "MACRO")
    (Whitespace " ")
    (Identifier "my_fn")))"#
  );
}

#[test]
fn duckdb__drop__macro_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP MACRO TABLE my_tbl_fn",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (KeywordMacro "MACRO")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "my_tbl_fn")))"#
  );
}

#[test]
fn duckdb__drop__table__cascade__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE t CASCADE",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn duckdb__drop__table__multiple__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE t1, t2",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "t2"))"#
  );
}
