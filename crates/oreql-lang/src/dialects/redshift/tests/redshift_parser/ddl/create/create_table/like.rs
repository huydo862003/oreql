use super::*;

#[test]
fn redshift__create_table__like__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t2 (LIKE t1)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "t1"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__like_including_all__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (LIKE src INCLUDING ALL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "src")
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (KeywordAll "ALL"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__like_including_defaults__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (LIKE source INCLUDING DEFAULTS)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "source")
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (Identifier "DEFAULTS"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__like_excluding_all__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (LIKE s EXCLUDING ALL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "s")
    (Whitespace " ")
    (KeywordExcluding "EXCLUDING")
    (Whitespace " ")
    (KeywordAll "ALL"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__like_including_constraints__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (LIKE s INCLUDING CONSTRAINTS)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "s")
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (Identifier "CONSTRAINTS"))
  (RParen ")"))"#
  );
}
