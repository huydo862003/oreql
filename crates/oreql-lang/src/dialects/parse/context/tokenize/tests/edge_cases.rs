use super::super::{ParserContext, TokenizeConfig};
use super::*;
use crate::OreqlStringPool;

/// Empty input produces only EOF
#[test]
fn empty_source() {
  assert_token_stream!("", r#"(Eof "")"#);
}

/// Only whitespace
#[test]
fn only_whitespace() {
  assert_token_stream!(
    "   ",
    r#"(Whitespace "   ")
(Eof "")"#
  );
}

/// Only a line comment
#[test]
fn only_line_comment() {
  assert_token_stream!(
    "-- just a comment",
    r#"(LineComment "-- just a comment")
(Eof "")"#
  );
}

/// Only a block comment
#[test]
fn only_block_comment() {
  assert_token_stream!(
    "/* only this */",
    r#"(BlockComment "/* only this */")
(Eof "")"#
  );
}

/// Two statements separated by semicolon
#[test]
fn multiple_statements() {
  assert_token_stream!(
    "SELECT 1; SELECT 2",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Semicolon ";")
(Whitespace " ")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Eof "")"#
  );
}

/// Full SELECT statement
#[test]
fn select_statement() {
  assert_token_stream!(
    "SELECT a, b FROM t",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(Identifier "a")
(Comma ",")
(Whitespace " ")
(Identifier "b")
(Whitespace " ")
(KeywordFrom "FROM")
(Whitespace " ")
(Identifier "t")
(Eof "")"#
  );
}

/// WHERE clause with comparison
#[test]
fn where_clause() {
  assert_token_stream!(
    "WHERE x > 1",
    r#"(KeywordWhere "WHERE")
(Whitespace " ")
(Identifier "x")
(Whitespace " ")
(Gt ">")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/* Peek and eat */

/// Peeking does not advance the offset
#[test]
fn peek_does_not_consume() {
  let pool = crate::OreqlStringPool::new("SELECT");
  let mut context = ParserContext::new(&pool);
  let config = TokenizeConfig::default();
  let peeked = context.peek_next_token::<TestDialect>(&config);
  assert_eq!(peeked.kind, OreqlSyntaxKind::KeywordSelect);
  let (kind, _) = context.eat_next_token::<TestDialect>(&config);
  assert_eq!(kind, OreqlSyntaxKind::KeywordSelect);
}

/// Eating a peeked token advances past it
#[test]
fn eat_peeked_advances_past_token() {
  let pool = OreqlStringPool::new("SELECT FROM");
  let mut context = ParserContext::new(&pool);
  let config = TokenizeConfig::default();
  let peeked = context.peek_next_token::<TestDialect>(&config);
  assert_eq!(peeked.kind, OreqlSyntaxKind::KeywordSelect);
  context.eat_next_token::<TestDialect>(&config);
  let (kind, _) = context.eat_next_token::<TestDialect>(&config);
  assert_eq!(kind, OreqlSyntaxKind::Whitespace);
  let (kind, _) = context.eat_next_token::<TestDialect>(&config);
  assert_eq!(kind, OreqlSyntaxKind::KeywordFrom);
}

/// Peeking caches tokens in a queue and eat_next_token / eat_peeked_token consume from the front
#[test]
fn peek_caches_token_and_eat_consumes_cache() {
  let pool = OreqlStringPool::new("SELECT FROM");
  let mut context = ParserContext::new(&pool);
  let config = TokenizeConfig::default();

  assert!(context.peek_cache.is_empty());
  let first = context.peek_next_token::<TestDialect>(&config);
  assert_eq!(first.kind, OreqlSyntaxKind::KeywordSelect);
  assert_eq!(context.peek_cache.len(), 1);

  let third = context.peek_nth_token::<TestDialect>(2, &config);
  assert_eq!(third.kind, OreqlSyntaxKind::KeywordFrom);
  assert_eq!(context.peek_cache.len(), 3);

  let (kind, _) = context.eat_next_token::<TestDialect>(&config);
  assert_eq!(kind, OreqlSyntaxKind::KeywordSelect);
  assert_eq!(context.peek_cache.len(), 2);

  let next = context.peek_next_token::<TestDialect>(&config);
  assert_eq!(next.kind, OreqlSyntaxKind::Whitespace);
  assert_eq!(context.peek_cache.len(), 2);

  context.eat_next_token::<TestDialect>(&config);
  assert_eq!(context.peek_cache.len(), 1);

  let (kind, _) = context.eat_next_token::<TestDialect>(&config);
  assert_eq!(kind, OreqlSyntaxKind::KeywordFrom);
  assert!(context.peek_cache.is_empty());
}

/* Token boundary transitions */

/// With doubled-quote escape, `'hello'world` is one string
/// because `'w` is treated as an escaped quote + following char
#[test]
fn string_then_identifier_with_doubled_escape() {
  let (output, diagnostics) = tokenize_and_diagnostic_snapshot::<TestDialect>("'hello'world");
  assert!(output.starts_with("(String"), "expected String token");
  assert!(
    !diagnostics.is_empty(),
    "unterminated because no closing quote"
  );
}

/// Non-ASCII character produces Error token via advance_char
#[test]
fn non_ascii_character() {
  assert_token_stream!(
    "\u{1F600}",
    r#"(Error "😀")
(Eof "")"#
  );
}

/// Single `-` is an operator, not the start of `--` comment
#[test]
fn single_dash_is_operator() {
  assert_token_stream!(
    "- 1",
    r#"(Minus "-")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/// Single `/` is an operator, not the start of `/*` comment
#[test]
fn single_slash_is_operator() {
  assert_token_stream!(
    "/ 1",
    r#"(Slash "/")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/// `{` without `#` is not a jinja comment
#[test]
fn lone_brace_is_not_jinja() {
  assert_token_stream!(
    "{ 1",
    r#"(LBrace "{")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}
