mod context;

use crate::{OreqlString, OreqlStringPool, OreqlSyntaxKind, SyntaxTree};

pub use context::default_tokenizer_config;
pub use context::tokenize::{
  PeekResult, TokenizeConfig, TokenizeIdentifierConfig, TokenizePrefixedStringConfig,
  TokenizeQuotedIdentifierConfig, TokenizeStringConfig,
};
pub use context::{ParseStatementConfig, ParserContext};

use context::default_parser_config::CreatableObjectKeywordsConfig;
use context::default_tokenizer_config::*;

pub trait DialectParser: Sized {
  /* Entrypoint - Don't override */
  #[inline]
  fn parse<'a>(string_pool: &'a OreqlStringPool<'a>) -> SyntaxTree {
    ParserContext::<Self>::new(string_pool).parse()
  }

  /* Parser methods - override to customize dialect behavior */

  /// Parse a single SQL statement, e.g. `SELECT ...`, `CREATE TABLE ...`, `INSERT INTO ...`
  #[inline]
  fn parse_statement(context: &mut ParserContext<'_, Self>) {
    context.parse_statement(&ParseStatementConfig::default());
  }

  /// Parse a `CREATE ...` DDL statement, e.g. `CREATE TABLE t (...)`, `CREATE VIEW v AS ...`
  #[inline]
  fn parse_create(context: &mut ParserContext<'_, Self>) {
    context.parse_create(CreatableObjectKeywordsConfig::default());
  }

  /// Parse a `CREATE TABLE ...` DDL statement, e.g. `CREATE TABLE t (id INT)`
  #[inline]
  fn parse_create_table(context: &mut ParserContext<'_, Self>) {
    context.parse_create_table();
  }

  /// Parse a `CREATE VIEW ...` DDL statement, e.g. `CREATE VIEW v AS SELECT 1`
  #[inline]
  fn parse_create_view(context: &mut ParserContext<'_, Self>) {
    context.parse_create_view();
  }

  /// Parse a `CREATE INDEX ...` DDL statement, e.g. `CREATE INDEX idx ON t (col)`
  #[inline]
  fn parse_create_index(context: &mut ParserContext<'_, Self>) {
    context.parse_create_index();
  }

  /// Parse a `CREATE DATABASE ...` DDL statement, e.g. `CREATE DATABASE db`
  #[inline]
  fn parse_create_database(context: &mut ParserContext<'_, Self>) {
    context.parse_create_database();
  }

  /// Parse a `CREATE SCHEMA ...` DDL statement, e.g. `CREATE SCHEMA s`
  #[inline]
  fn parse_create_schema(context: &mut ParserContext<'_, Self>) {
    context.parse_create_schema();
  }

  /// Parse a `CREATE SEQUENCE ...` DDL statement, e.g. `CREATE SEQUENCE seq START WITH 1`
  #[inline]
  fn parse_create_sequence(context: &mut ParserContext<'_, Self>) {
    context.parse_create_sequence();
  }

  /// Parse a `CREATE FUNCTION ...` DDL statement, e.g. `CREATE FUNCTION f() RETURNS INT`
  #[inline]
  fn parse_create_function(context: &mut ParserContext<'_, Self>) {
    context.parse_create_function();
  }

  /// Parse a `CREATE PROCEDURE ...` DDL statement, e.g. `CREATE PROCEDURE p() BEGIN ... END`
  #[inline]
  fn parse_create_procedure(context: &mut ParserContext<'_, Self>) {
    context.parse_create_procedure();
  }

  /// Parse a `CREATE TRIGGER ...` DDL statement, e.g. `CREATE TRIGGER trg AFTER INSERT ON t`
  #[inline]
  fn parse_create_trigger(context: &mut ParserContext<'_, Self>) {
    context.parse_create_trigger();
  }

  /// Parse a `CREATE TYPE ...` DDL statement, e.g. `CREATE TYPE mood AS ENUM ('sad', 'happy')`
  #[inline]
  fn parse_create_type(context: &mut ParserContext<'_, Self>) {
    context.parse_create_type();
  }

  /// Parse an `ALTER ...` DDL statement, e.g. `ALTER TABLE t ADD COLUMN c INT`
  #[inline]
  fn parse_alter(context: &mut ParserContext<'_, Self>) {
    context.parse_alter();
  }

  /// Parse a `DROP ...` DDL statement, e.g. `DROP TABLE IF EXISTS t`
  #[inline]
  fn parse_drop(context: &mut ParserContext<'_, Self>) {
    context.parse_drop();
  }

  /// Parse a `TRUNCATE ...` statement, e.g. `TRUNCATE TABLE t`
  #[inline]
  fn parse_truncate(context: &mut ParserContext<'_, Self>) {
    context.parse_truncate();
  }

  /// Parse an `INSERT ...` DML statement, e.g. `INSERT INTO t (a, b) VALUES (1, 2)`
  #[inline]
  fn parse_insert(context: &mut ParserContext<'_, Self>) {
    context.parse_insert();
  }

  /// Parse an `UPDATE ...` DML statement, e.g. `UPDATE t SET a = 1 WHERE b = 2`
  #[inline]
  fn parse_update(context: &mut ParserContext<'_, Self>) {
    context.parse_update();
  }

  /// Parse a `DELETE ...` DML statement, e.g. `DELETE FROM t WHERE id = 1`
  #[inline]
  fn parse_delete(context: &mut ParserContext<'_, Self>) {
    context.parse_delete();
  }

  /// Parse a `MERGE ...` DML statement, e.g. `MERGE INTO t USING s ON ...`
  #[inline]
  fn parse_merge(context: &mut ParserContext<'_, Self>) {
    context.parse_merge();
  }

  /// Parse a `SELECT ...` query, e.g. `SELECT a, b FROM t WHERE a > 0`
  #[inline]
  fn parse_select(context: &mut ParserContext<'_, Self>) {
    context.parse_select();
  }

  /// Parse a DML query statement, e.g. `SELECT ...`, `WITH ...`, `VALUES ...`, `FROM ...`, or `(SELECT ...)`
  #[inline]
  fn parse_dml_query_statement(context: &mut ParserContext<'_, Self>) {
    context.parse_dml_query_statement();
  }

  /// Parse an expression or utility/command statement, e.g. `SHOW TABLES` or `1 + 2`
  #[inline]
  fn parse_expression_or_command_statement(context: &mut ParserContext<'_, Self>) {
    context.parse_expression_or_command_statement();
  }

  /// Parse modifiers before `TABLE`,
  /// e.g. `CREATE [OR REPLACE] [TEMPORARY | VOLATILE | GLOBAL]`
  #[inline]
  fn parse_create_pre_table(context: &mut ParserContext<'_, Self>) {
    context.parse_create_pre_table();
  }

  /// Parse clauses after `TABLE` and before the body,
  /// e.g. `[IF NOT EXISTS] tbl_name`
  #[inline]
  fn parse_create_post_table(context: &mut ParserContext<'_, Self>) {
    context.parse_create_post_table();
  }

  /// Parse the table body (column definitions, constraints, or `AS SELECT ...`),
  /// e.g. `(id INT PRIMARY KEY, name VARCHAR(255))`
  #[inline]
  fn parse_create_table_body(context: &mut ParserContext<'_, Self>) {
    context.parse_create_table_body();
  }

  /// Parse a `GRANT ...` DCL statement, e.g. `GRANT SELECT ON t TO user`
  #[inline]
  fn parse_grant(context: &mut ParserContext<'_, Self>) {
    context.parse_grant();
  }

  /// Parse a `REVOKE ...` DCL statement, e.g. `REVOKE SELECT ON t FROM user`
  #[inline]
  fn parse_revoke(context: &mut ParserContext<'_, Self>) {
    context.parse_revoke();
  }

  /// Parse a `BEGIN ...` transaction statement, e.g. `BEGIN TRANSACTION`
  #[inline]
  fn parse_begin(context: &mut ParserContext<'_, Self>) {
    context.parse_begin();
  }

  /// Parse a `COMMIT ...` transaction statement, e.g. `COMMIT`
  #[inline]
  fn parse_commit(context: &mut ParserContext<'_, Self>) {
    context.parse_commit();
  }

  /// Parse a `ROLLBACK ...` transaction statement, e.g. `ROLLBACK TO SAVEPOINT sp`
  #[inline]
  fn parse_rollback(context: &mut ParserContext<'_, Self>) {
    context.parse_rollback();
  }

  /* Tokenizer methods - override to customize dialect behavior */

  /// Consume and return the next token (including trivia)
  #[inline]
  fn tokenize_next(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.eat_next_token(&TokenizeConfig::default())
  }

  /// Peek at the next token without consuming it
  #[inline]
  fn peek_next_token<'a>(context: &'a mut ParserContext<'_, Self>) -> &'a PeekResult {
    context.peek_next_token(&TokenizeConfig::default())
  }

  /// Peek at the `n`-th token ahead without consuming it
  #[inline]
  fn peek_nth_token<'a>(context: &'a mut ParserContext<'_, Self>, n: usize) -> &'a PeekResult {
    context.peek_nth_token(n, &TokenizeConfig::default())
  }

  /// Peek at the next non-trivia token without consuming it
  #[inline]
  fn peek_next_significant_token<'a>(context: &'a mut ParserContext<'_, Self>) -> &'a PeekResult {
    context.peek_next_significant_token(&TokenizeConfig::default())
  }

  /// Consume and return the next token (including trivia)
  #[inline]
  fn eat_next_token(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.eat_next_token(&TokenizeConfig::default())
  }

  /// Consume any leading trivia, then consume and return the next significant token
  #[inline]
  fn eat_next_significant_token(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.eat_next_significant_token(&TokenizeConfig::default())
  }

  /// Consume consecutive whitespace tokens
  #[inline]
  fn consume_whitespace(context: &mut ParserContext<'_, Self>) {
    context.consume_whitespace(&TokenizeConfig::default())
  }

  /// Consume consecutive trivia tokens (whitespace, newlines, and comments)
  #[inline]
  fn consume_trivia(context: &mut ParserContext<'_, Self>) {
    context.consume_trivia(&TokenizeConfig::default())
  }

  /// Tokenize a run of horizontal whitespace, e.g. spaces or tabs
  #[inline]
  fn tokenize_whitespace(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_whitespace()
  }

  /// Tokenize a newline sequence, e.g. `\n` or `\r\n`
  #[inline]
  fn tokenize_newline(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_newline()
  }

  /// Tokenize a numeric literal, e.g. `42`, `3.14`, or `1e-5`
  #[inline]
  fn tokenize_number_lit(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_number_lit()
  }

  /// Tokenize an unquoted identifier or keyword, e.g. `SELECT` or `my_col`
  #[inline]
  fn tokenize_identifier_or_keyword(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_identifier_or_keyword(&TokenizeIdentifierConfig::default())
  }

  /// Tokenize a string literal, e.g. `'hello'`
  #[inline]
  fn tokenize_string_lit(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_string_lit(&TokenizeStringConfig {
      quotes: StringQuotesConfig::default(),
      escape_bytes: StringEscapeBytesConfig::default(),
    })
  }

  /// Tokenize a quoted identifier, e.g. `"my_col"` or `` `my_col` ``
  #[inline]
  fn tokenize_quoted_identifier(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_quoted_identifier(&TokenizeQuotedIdentifierConfig {
      quotes: IdentifierQuotesConfig::default(),
      escape_bytes: IdentifierEscapeBytesConfig::default(),
    })
  }

  /// Tokenize a single-line comment, e.g. `-- comment`
  #[inline]
  fn tokenize_inline_comment(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_inline_comment(InlineCommentStartsConfig::default())
  }

  /// Skip leading trivia (whitespace, newlines, and comments)
  #[inline]
  fn skip_trivia(context: &mut ParserContext<'_, Self>) {
    context.skip_trivia(
      InlineCommentStartsConfig::default(),
      BlockCommentDelimitersConfig::default(),
    );
  }

  /// Tokenize a block comment between `open` and `close`, e.g. `/* comment */`
  #[inline]
  fn tokenize_block_comment(
    context: &mut ParserContext<'_, Self>,
    open: &[u8],
    close: &[u8],
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_nested_block_comment(open, close)
  }

  /// Tokenize an operator or punctuation sequence, e.g. `>=` or `||`
  #[inline]
  fn tokenize_operator(
    context: &mut ParserContext<'_, Self>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_operator(OperatorsConfig::default())
  }

  /// Tokenize a prefixed string literal, e.g. `X'1A'`, `B'01'`, or `N'abc'`
  #[inline]
  fn tokenize_prefixed_string(
    context: &mut ParserContext<'_, Self>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_prefixed_string(&TokenizePrefixedStringConfig {
      bit_strings: BitStringDelimitersConfig::default(),
      hex_strings: HexStringDelimitersConfig::default(),
      byte_strings: ByteStringDelimitersConfig::default(),
      raw_strings: RawStringDelimitersConfig::default(),
      national_strings: NationalStringDelimitersConfig::default(),
      unicode_strings: UnicodeStringDelimitersConfig::default(),
      heredoc_strings: HeredocDelimitersConfig::default(),
      string_escape_bytes: StringEscapeBytesConfig::default(),
      byte_string_escape_bytes: ByteStringEscapeBytesConfig::default(),
      are_escapes_allowed_in_raw_strings: AreEscapesAllowedInRawStringsConfig::default(),
    })
  }

  /// Tokenize a variable reference, e.g. `@var` or `$1`
  #[inline]
  fn tokenize_variable(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_variable(VariableAllowedBytesConfig::default())
  }
}
