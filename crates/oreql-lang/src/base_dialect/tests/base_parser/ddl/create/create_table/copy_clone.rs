use super::*;

#[test]
fn base__create_table_like() {
  assert_tree!(
    "CREATE TABLE t LIKE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#
  );
}

#[test]
fn base__create_table_like_including_excluding() {
  assert_tree!(
    "CREATE TABLE t LIKE other INCLUDING DEFAULTS EXCLUDING CONSTRAINTS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))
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
fn base__create_table_shallow_clone_and_copy() {
  assert_tree!(
    "CREATE TABLE t SHALLOW CLONE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordShallow "SHALLOW")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#
  );

  assert_tree!(
    "CREATE TABLE t COPY other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordCopy "COPY")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#
  );
}

#[test]
fn base__create_table_as_table_reference() {
  assert_tree!(
    "CREATE TABLE t AS other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#
  );
}

#[test]
fn base__create_table_like_parenthesized() {
  assert_tree!(
    "CREATE TABLE t LIKE (other)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (LParen "(")
    (TableReference
      (Identifier "other"))
    (RParen ")")))"#,
    vec![]
  );
}

#[test]
fn base__create_table_as_table_and_bare_table() {
  assert_tree!(
    "CREATE TABLE t AS TABLE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#,
    vec![]
  );

  assert_tree!(
    "CREATE TABLE t TABLE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#,
    vec![]
  );
}

#[test]
fn base__create_table_as_clone_of_and_deep_clone() {
  assert_tree!(
    "CREATE TABLE t AS CLONE OF other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (KeywordOf "OF")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#,
    vec![]
  );

  assert_tree!(
    "CREATE TABLE t DEEP CLONE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordDeep "DEEP")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#,
    vec![]
  );
}

#[test]
fn base__create_table_with_data_and_with_no_data() {
  assert_tree!(
    "CREATE TABLE t AS other WITH NO DATA",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "other"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordData "DATA"))"#,
    vec![]
  );

  assert_tree!(
    "CREATE TABLE t AS other WITH DATA",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "other"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordData "DATA"))"#,
    vec![]
  );
}
