use super::*;

#[test]
fn postgres__create_table__like__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t LIKE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "other")))"#
  );
}

#[test]
fn postgres__create_table__like_including_excluding__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t LIKE other INCLUDING DEFAULTS EXCLUDING CONSTRAINTS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "other")
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (Identifier "DEFAULTS")
    (Whitespace " ")
    (KeywordExcluding "EXCLUDING")
    (Whitespace " ")
    (Identifier "CONSTRAINTS")))"#
  );
}

#[test]
fn postgres__create_table__as_table_reference__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t AS other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "other"))"#
  );
}

#[test]
fn postgres__create_table__like_parenthesized__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t LIKE (other)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (LParen "(")
    (Identifier "other")
    (RParen ")")))"#,
    vec![]
  );
}

#[test]
fn postgres__create_table__as_table_and_bare_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t AS TABLE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "other"))"#,
    vec![]
  );

  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t TABLE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "other"))"#,
    vec![]
  );
}

#[test]
fn postgres__create_table__as_clone_of_and_deep_clone__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t AS CLONE OF other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "other")))"#,
    vec![]
  );

  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t DEEP CLONE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordDeep "DEEP")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "other")))"#,
    vec![]
  );
}

#[test]
fn postgres__create_table__with_data_and_with_no_data__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t AS other WITH NO DATA",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "other")
  (WithDataClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordData "DATA")))"#,
    vec![]
  );

  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t AS other WITH DATA",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "other")
  (WithDataClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordData "DATA")))"#,
    vec![]
  );
}
