use super::*;

#[test]
fn base__create_table__like__should_parse() {
  assert_tree!(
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
fn base__create_table__like_including_excluding__should_parse() {
  assert_tree!(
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
    (KeywordConstraints "CONSTRAINTS")))"#
  );
}

#[test]
fn base__create_table__shallow_clone_and_copy__should_parse() {
  assert_tree!(
    "CREATE TABLE t SHALLOW CLONE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordShallow "SHALLOW")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "other")))"#
  );

  assert_tree!(
    "CREATE TABLE t COPY other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordCopy "COPY")
    (Whitespace " ")
    (Identifier "other")))"#
  );
}

#[test]
fn base__create_table__as_table_reference__should_parse() {
  assert_tree!(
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
fn base__create_table__like_parenthesized__should_parse() {
  assert_tree!(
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
fn base__create_table__as_table_and_bare_table__should_parse() {
  assert_tree!(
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
fn base__create_table__as_clone_of_and_deep_clone__should_parse() {
  assert_tree!(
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

/// CREATE TABLE AS SELECT: materialize a query result as a new table (CTAS)
#[test]
fn base__create_table__as_select__should_parse() {
  assert_tree!(
    "CREATE TABLE archived AS SELECT * FROM orders WHERE status = 'closed'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "archived")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "orders")))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "status")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'closed'"))))))"#
  );
}

#[test]
fn base__create_table__with_data_and_with_no_data__should_parse() {
  assert_tree!(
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

#[test]
fn base__create_table__clone_for_system_time__should_parse() {
  assert_tree!(
    "CREATE TABLE t CLONE src FOR SYSTEM_TIME AS OF '2024-01-01'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "src")
    (ForSystemTimeClause
      (Whitespace " ")
      (KeywordFor "FOR")
      (Whitespace " ")
      (KeywordSystemTime "SYSTEM_TIME")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordOf "OF")
      (StringLiteral
        (Whitespace " ")
        (String "'2024-01-01'")))))"#,
    vec![]
  );
}
