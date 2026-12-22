use super::*;

/// SET variable with TO syntax
#[test]
fn postgres__set__to_syntax__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET search_path TO myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// SET variable with = syntax
#[test]
fn postgres__set__equals_syntax__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET search_path = myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// SET LOCAL variable
#[test]
fn postgres__set__local__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET LOCAL search_path TO myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// SET SESSION variable
#[test]
fn postgres__set__session__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET SESSION search_path TO myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// SET variable TO DEFAULT
#[test]
fn postgres__set__to_default__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET search_path TO DEFAULT",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordDefault "DEFAULT"))"#
  );
}
