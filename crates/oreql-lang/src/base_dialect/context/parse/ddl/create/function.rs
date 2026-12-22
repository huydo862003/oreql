//! Backbone parsing methods for `CREATE FUNCTION`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] FUNCTION name (params) [2]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`
  /// - [2] post-params properties, e.g `RETURNS type`, `LANGUAGE lang`, `AS body`
  pub fn parse_create_function<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    // Consume `CREATE` and parse prefix modifiers
    self.eat_next_significant_token::<D>();
    D::parse_create_function_prefix_modifier(self);

    // Expect `[TABLE] FUNCTION` and parse postfix modifiers
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordFunction,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "FUNCTION",
      },
    );
    D::parse_create_function_postfix_modifier(self);

    // Parse function name and optional parameter list
    D::parse_name_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.eat_next_significant_token::<D>(); // (
      self.parse_create_routine_params::<D>();
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }

    // Parse post-params properties (`RETURNS`, `LANGUAGE`, `AS body`, `BEGIN ... END`)
    D::parse_create_function_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateFunctionStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `FUNCTION` or `PROCEDURE`, e.g `OR REPLACE`
  pub fn parse_create_routine_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `FUNCTION` or `PROCEDURE`, e.g `IF NOT EXISTS`
  pub fn parse_create_routine_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-params properties for a routine, e.g `RETURNS type`, `LANGUAGE lang`
  pub fn parse_create_routine_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /* Helpers and dispatch handlers */

  /// Parse comma-separated routine parameters: `[IN|OUT|INOUT] name type, ...`
  pub(crate) fn parse_create_routine_params<D: DialectParser>(&mut self) {
    loop {
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
        || self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
      {
        break;
      }

      self.builder.start_node();

      // Optional IN/OUT/INOUT modifier
      if !self.eat_if::<D>(OreqlSyntaxKind::KeywordIn)
        && !self.eat_if::<D>(OreqlSyntaxKind::KeywordOut)
      {
        self.eat_if::<D>(OreqlSyntaxKind::KeywordInout);
      }

      // Parameter name
      D::parse_identifier(self);

      // Parameter type
      D::parse_data_type(self);

      // Optional default val: `DEFAULT expr` or `= expr`
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordDefault) || self.eat_if::<D>(OreqlSyntaxKind::Eq)
      {
        D::parse_expression(self);
      }

      // Optional VARYING modifier (T-SQL CURSOR VARYING)
      self.eat_if::<D>(OreqlSyntaxKind::KeywordVarying);
      // Optional READONLY modifier (T-SQL)
      self.eat_if::<D>(OreqlSyntaxKind::KeywordReadonly);
      // Optional trailing OUT / OUTPUT modifier (T-SQL)
      if !self.eat_if::<D>(OreqlSyntaxKind::KeywordOutput) {
        self.eat_if::<D>(OreqlSyntaxKind::KeywordOut);
      }

      self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);

      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }

  /// [Dispatch handler] `RETURNS [SETOF] type | RETURNS TABLE (col_defs)`
  pub(crate) fn parse_routine_returns<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReturns));
    self.eat_next_significant_token::<D>(); // RETURNS
    // `RETURNS TABLE (col_name type, ...)` - PostgreSQL table-returning function with explicit columns
    // Only trigger when TABLE is immediately followed by `(`: otherwise fall through to
    // parse_data_type so that `RETURNS TABLE` without column list (e.g T-SQL) wraps TABLE in DataType
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTable)
      && self.peek_nth_significant_token::<D>(1).kind == OreqlSyntaxKind::LParen
    {
      self.eat_next_significant_token::<D>(); // TABLE
      self.eat_next_significant_token::<D>(); // (
      while !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
      ) {
        self.parse_non_cta_column_definition::<D>();
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.eat_if::<D>(OreqlSyntaxKind::RParen);
      return;
    }
    // `RETURNS SETOF type` - PostgreSQL set-returning function
    // SETOF is not a keyword, appears as an identifier
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Identifier
    ) {
      let string = {
        let peek = self.peek_next_significant_token::<D>();
        peek.string
      };
      if string.get(self.string_pool).eq_ignore_ascii_case(b"SETOF") {
        self.eat_next_significant_token::<D>(); // SETOF (identifier)
      }
    }
    D::parse_data_type(self);
  }

  /// [Dispatch handler] `LANGUAGE identifier`
  pub(crate) fn parse_routine_language<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLanguage));
    self.eat_next_significant_token::<D>(); // LANGUAGE
    D::parse_identifier(self);
  }

  /// [Dispatch handler] `AS body`: parses string literal, heredoc string, or BEGIN...END block
  pub(crate) fn parse_routine_as_body<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAs));
    self.eat_next_significant_token::<D>(); // AS
    let kind = self.next_significant_kind::<D>();
    match kind {
      // String literal body, e.g `AS 'SELECT 1'`
      OreqlSyntaxKind::String => {
        self.eat_next_significant_token::<D>();
      }
      // Dollar-quoted body, e.g `AS $$SELECT 1$$`
      OreqlSyntaxKind::HeredocString => {
        self.eat_next_significant_token::<D>();
      }
      // BEGIN...END block (tracks nested BEGIN and CASE blocks)
      OreqlSyntaxKind::KeywordBegin => {
        self.parse_routine_begin_end_block::<D>();
      }
      // Parenthesized expression body, e.g BigQuery `AS (x + y)`
      OreqlSyntaxKind::LParen => {
        D::parse_expression(self);
      }
      // Unknown body form: emit specific diagnostic and recover without duplicate error
      _ => {
        let range = self.peek_next_significant_token::<D>().string;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "string literal, dollar-quoted string, or BEGIN",
          },
          range.start_byte_offset,
          range.end_byte_offset,
        );
        self.consume_error_tokens_until::<D>(|_| false);
      }
    }
  }

  /// Parse a `BEGIN ... END` block, tracking nested `BEGIN` and `CASE` blocks
  pub(crate) fn parse_routine_begin_end_block<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBegin));
    self.eat_next_significant_token::<D>(); // BEGIN

    // Track nesting depth for BEGIN/CASE blocks
    let mut depth: usize = 1;
    while depth > 0 {
      let next = self.next_significant_kind::<D>();

      // Handle unexpected EOF
      if next == OreqlSyntaxKind::Eof {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedToken { expected: "END" },
          start,
          end,
        );
        break;
      }
      // Track nested BEGIN/CASE to match correct END
      if matches!(
        next,
        OreqlSyntaxKind::KeywordBegin | OreqlSyntaxKind::KeywordCase
      ) {
        depth += 1;
      } else if next == OreqlSyntaxKind::KeywordEnd {
        depth -= 1;
        if depth == 0 {
          self.eat_next_significant_token::<D>(); // END
          break;
        }
      }
      self.eat_next_significant_token::<D>();
    }
  }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::base_dialect::DialectParser;
  use crate::base_dialect::context::ParserContext;
  use crate::tests::utils::TestBaseDialect;
  use crate::{OreqlDiagnosticKind, OreqlStringPool, assert_tree};

  #[test]
  fn create_function_returns_language__should_parse() {
    assert_tree!(
      "CREATE FUNCTION f(x INT) RETURNS INT LANGUAGE SQL AS 'SELECT x + 1'",
      r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'SELECT x + 1'"))"#
    );
  }

  #[test]
  fn create_or_replace_function__should_parse() {
    assert_tree!(
      "CREATE OR REPLACE FUNCTION f() RETURNS VOID LANGUAGE plpgsql AS 'BEGIN NULL; END;'",
      r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (Identifier "VOID"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'BEGIN NULL; END;'"))"#
    );
  }

  #[test]
  fn create_function__should_parse() {
    assert_tree!(
      "CREATE FUNCTION f() RETURNS INT LANGUAGE SQL AS 'SELECT 1'",
      r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'SELECT 1'"))"#
    );
  }

  #[test]
  fn create_function_begin_with_nested_case_end__should_parse() {
    assert_tree!(
      "CREATE FUNCTION f() RETURNS INT AS BEGIN SELECT CASE WHEN 1 THEN 2 END; END",
      r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (KeywordCase "CASE")
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (Whitespace " ")
  (Number "1")
  (Whitespace " ")
  (KeywordThen "THEN")
  (Whitespace " ")
  (Number "2")
  (Whitespace " ")
  (KeywordEnd "END")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
    );
  }

  #[test]
  fn create_function_unclosed_begin__should_emit_diagnostic() {
    let pool = OreqlStringPool::new("CREATE FUNCTION f() RETURNS INT AS BEGIN SELECT 1");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .map(|diag| &diag.kind)
        .collect::<Vec<_>>(),
      vec![&OreqlDiagnosticKind::ExpectedToken { expected: "END" }]
    );
  }

  #[test]
  fn create_function_if_not_exists_default_param_direct_begin__should_parse() {
    assert_tree!(
      "CREATE FUNCTION IF NOT EXISTS f(x INT DEFAULT 0) RETURNS INT BEGIN SELECT x; END",
      r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "x")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
    );
  }

  #[test]
  fn create_function_invalid_as_body_emits_single_diagnostic__should_parse() {
    let pool = OreqlStringPool::new("CREATE FUNCTION f() RETURNS INT AS 123");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .map(|diag| &diag.kind)
        .collect::<Vec<_>>(),
      vec![&OreqlDiagnosticKind::ExpectedOneOf {
        expected: "string literal, dollar-quoted string, or BEGIN",
      }]
    );
  }
}
