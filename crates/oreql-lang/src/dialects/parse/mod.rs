mod context;

use crate::{OreqlString, OreqlStringPool, OreqlSyntaxKind, SyntaxTree};

pub use context::ParserContext;
pub use context::default_tokenizer_config;
pub use context::tokenize::{
  PeekResult, TokenizeConfig, TokenizeIdentifierConfig, TokenizePrefixedStringConfig,
  TokenizeQuotedIdentifierConfig, TokenizeStringConfig,
};

use context::default_tokenizer_config::*;

pub trait DialectParser: Sized {
  /* Entrypoint - Don't override */
  fn parse<'a>(string_pool: &'a OreqlStringPool<'a>) -> SyntaxTree {
    ParserContext::<Self>::new(string_pool).parse()
  }

  /* Parser methods - override to customize dialect behavior */

  /// Parse a single SQL statement, e.g. `SELECT ...`, `CREATE TABLE ...`, `INSERT INTO ...`
  #[inline]
  fn parse_statement(context: &mut ParserContext<'_, Self>) {
    context.parse_statement();
  }

  /// Parse a `CREATE ...` DDL statement, e.g. `CREATE TABLE t (...)`, `CREATE VIEW v AS ...`
  #[inline]
  fn parse_create(context: &mut ParserContext<'_, Self>) {
    context.parse_create();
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

  #[inline]
  fn tokenize_next(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.eat_next_token(&TokenizeConfig::default())
  }

  #[inline]
  fn peek_next_token<'a>(context: &'a mut ParserContext<'_, Self>) -> &'a PeekResult {
    context.peek_next_token(&TokenizeConfig::default())
  }

  #[inline]
  fn peek_nth_token<'a>(context: &'a mut ParserContext<'_, Self>, n: usize) -> &'a PeekResult {
    context.peek_nth_token(n, &TokenizeConfig::default())
  }

  #[inline]
  fn peek_next_significant_token<'a>(context: &'a mut ParserContext<'_, Self>) -> &'a PeekResult {
    context.peek_next_significant_token(&TokenizeConfig::default())
  }

  #[inline]
  fn eat_next_token(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.eat_next_token(&TokenizeConfig::default())
  }

  #[inline]
  fn eat_next_significant_token(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.eat_next_significant_token(&TokenizeConfig::default())
  }

  #[inline]
  fn consume_whitespace(context: &mut ParserContext<'_, Self>) {
    context.consume_whitespace(&TokenizeConfig::default())
  }

  #[inline]
  fn consume_trivia(context: &mut ParserContext<'_, Self>) {
    context.consume_trivia(&TokenizeConfig::default())
  }

  fn tokenize_whitespace(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_whitespace()
  }

  fn tokenize_newline(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_newline()
  }

  fn tokenize_number_lit(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_number_lit()
  }

  fn tokenize_identifier_or_keyword(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_identifier_or_keyword(&TokenizeIdentifierConfig::default())
  }

  fn tokenize_string_lit(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_string_lit(&TokenizeStringConfig {
      quotes: StringQuotesConfig::default(),
      escape_bytes: StringEscapeBytesConfig::default(),
    })
  }

  fn tokenize_quoted_identifier(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_quoted_identifier(&TokenizeQuotedIdentifierConfig {
      quotes: IdentifierQuotesConfig::default(),
      escape_bytes: IdentifierEscapeBytesConfig::default(),
    })
  }

  fn tokenize_inline_comment(
    context: &mut ParserContext<'_, Self>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_inline_comment(InlineCommentStartsConfig::default())
  }

  fn skip_trivia(context: &mut ParserContext<'_, Self>) {
    context.skip_trivia(
      InlineCommentStartsConfig::default(),
      BlockCommentDelimitersConfig::default(),
    );
  }

  fn tokenize_block_comment(
    context: &mut ParserContext<'_, Self>,
    open: &[u8],
    close: &[u8],
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_nested_block_comment(open, close)
  }

  fn tokenize_operator(
    context: &mut ParserContext<'_, Self>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_operator(OperatorsConfig::default())
  }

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

  fn tokenize_variable(context: &mut ParserContext<'_, Self>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_variable(VariableAllowedBytesConfig::default())
  }
}
