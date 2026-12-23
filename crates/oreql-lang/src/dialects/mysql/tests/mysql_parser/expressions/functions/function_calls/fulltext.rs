use super::*;

/// Basic MATCH AGAINST in natural language mode (default)
#[test]
fn mysql__match_against__natural_language__should_parse() {
  assert_expression!(
    MysqlDialect,
    "MATCH(title, body) AGAINST('database')",
    r#"(MatchAgainstExpression
  (KeywordMatch "MATCH")
  (LParen "(")
  (Identifier "title")
  (Comma ",")
  (Whitespace " ")
  (Identifier "body")
  (RParen ")")
  (Whitespace " ")
  (KeywordAgainst "AGAINST")
  (LParen "(")
  (StringLiteral
    (String "'database'"))
  (RParen ")"))"#
  );
}

/// MATCH AGAINST IN BOOLEAN MODE
#[test]
fn mysql__match_against__boolean_mode__should_parse() {
  assert_expression!(
    MysqlDialect,
    "MATCH(title) AGAINST('database' IN BOOLEAN MODE)",
    r#"(MatchAgainstExpression
  (KeywordMatch "MATCH")
  (LParen "(")
  (Identifier "title")
  (RParen ")")
  (Whitespace " ")
  (KeywordAgainst "AGAINST")
  (LParen "(")
  (StringLiteral
    (String "'database'"))
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (KeywordBoolean "BOOLEAN")
  (Whitespace " ")
  (KeywordMode "MODE")
  (RParen ")"))"#
  );
}

/// MATCH AGAINST IN NATURAL LANGUAGE MODE WITH QUERY EXPANSION
#[test]
fn mysql__match_against__with_query_expansion__should_parse() {
  assert_expression!(
    MysqlDialect,
    "MATCH(col) AGAINST('term' WITH QUERY EXPANSION)",
    r#"(MatchAgainstExpression
  (KeywordMatch "MATCH")
  (LParen "(")
  (Identifier "col")
  (RParen ")")
  (Whitespace " ")
  (KeywordAgainst "AGAINST")
  (LParen "(")
  (StringLiteral
    (String "'term'"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (Identifier "EXPANSION")
  (RParen ")"))"#
  );
}

/// MATCH AGAINST with multiple columns
#[test]
fn mysql__match_against__multi_column__should_parse() {
  assert_expression!(
    MysqlDialect,
    "MATCH(title, body) AGAINST('search term')",
    r#"(MatchAgainstExpression
  (KeywordMatch "MATCH")
  (LParen "(")
  (Identifier "title")
  (Comma ",")
  (Whitespace " ")
  (Identifier "body")
  (RParen ")")
  (Whitespace " ")
  (KeywordAgainst "AGAINST")
  (LParen "(")
  (StringLiteral
    (String "'search term'"))
  (RParen ")"))"#
  );
}
