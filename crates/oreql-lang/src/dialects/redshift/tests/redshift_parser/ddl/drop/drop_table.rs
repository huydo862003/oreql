use super::*;

#[test]
fn redshift__drop_table__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__drop_table__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__drop_table__cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__drop_table__restrict__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP TABLE t RESTRICT",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn redshift__drop_table__if_exists_multi__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP TABLE IF EXISTS t1, t2",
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
  (Identifier "t1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "t2"))"#
  );
}

#[test]
fn redshift__drop_table__multi__should_parse() {
  assert_tree!(
    RedshiftDialect,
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

#[test]
fn redshift__drop_table__if_exists_cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP TABLE IF EXISTS t CASCADE",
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
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
