use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] TRIGGER [2] name [3] [4] ON table [FOR EACH {ROW|STATEMENT}] [WHEN (expr)] { EXECUTE ... | BEGIN ... END }`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`, `CONSTRAINT`, `TEMP`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] timing via dispatch, e.g `BEFORE`, `AFTER`, `INSTEAD OF`
  /// - [4] events via dispatch, e.g `INSERT`, `UPDATE`, `DELETE`
  #[inline]
  pub fn parse_create_trigger<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    self.eat_next_significant_token::<D>(); // CREATE / REPLACE

    // [1] prefix modifiers via dispatch
    D::parse_create_trigger_prefix_modifier(self);

    self.expect::<D>(
      OreqlSyntaxKind::KeywordTrigger,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "TRIGGER",
      },
    );

    // [2] postfix modifiers via dispatch
    D::parse_create_trigger_postfix_modifier(self);

    // Trigger name
    D::parse_identifier(self);

    // [3] Timing via dispatch: BEFORE | AFTER | INSTEAD OF
    D::parse_create_trigger_timing(self);

    // [4] Event(s) via dispatch: INSERT | UPDATE | DELETE, possibly OR-separated
    D::parse_create_trigger_events(self);

    // Recover unexpected tokens between events and ON keyword
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordOn
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      self.synchronize_trigger_to_on::<D>();
    }

    // ON table
    if self.expect::<D>(
      OreqlSyntaxKind::KeywordOn,
      OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
    ) {
      D::parse_table_reference(self);
    }

    // [5] post-ON properties via dispatch, e.g `REFERENCING ...`, `DEFERRABLE`, `FOLLOWS`
    D::parse_create_trigger_post_on(self);

    // Optional FOR EACH ROW | FOR EACH STATEMENT
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
      let (each_kind, each_text) = {
        let peek = self.peek_next_significant_token::<D>();
        (peek.kind, peek.string)
      };
      if each_kind == OreqlSyntaxKind::Identifier
        && each_text
          .get(self.string_pool)
          .eq_ignore_ascii_case(b"EACH")
      {
        self.eat_next_significant_token::<D>(); // EACH
      } else {
        self.emit_error(
          OreqlDiagnosticKind::ExpectedToken { expected: "EACH" },
          each_text.start_byte_offset,
          each_text.end_byte_offset,
        );
      }
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordRow | OreqlSyntaxKind::KeywordStatement
      ) {
        self.eat_next_significant_token::<D>();
      } else {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "ROW or STATEMENT",
          },
          start,
          end,
        );
      }
    }

    // Optional WHEN (condition)
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordWhen)
      && self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen)
    {
      self.eat_next_significant_token::<D>(); // (
      D::parse_expression(self);
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }

    // Trigger body via dispatch table (`EXECUTE ...`, `BEGIN ... END`, `AS BEGIN ... END`)
    D::parse_create_trigger_body(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTriggerStatement);
  }

  /// [Backbone] Parse trigger body via dispatch table, e.g `EXECUTE FUNCTION ...`, `BEGIN ... END`, `AS BEGIN ... END`
  #[inline]
  pub fn parse_create_trigger_body<D: DialectParser>(&mut self, bodies: &SyntaxDispatchTable) {
    if let Some((entry, matched_count)) = bodies.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    }
  }

  /// [Dispatch handler] Parse `EXECUTE {FUNCTION|PROCEDURE} func_name(args)` trigger body
  #[inline]
  pub(crate) fn parse_trigger_execute_body<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExecute));
    self.eat_next_significant_token::<D>(); // EXECUTE
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordFunction) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordProcedure);
    }
    D::parse_function_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_expression_list::<D>();
    }
  }

  /// [Dispatch handler] Parse `AS BEGIN ... END` trigger body (T-SQL)
  #[inline]
  pub(crate) fn parse_trigger_as_begin_body<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAs));
    self.eat_next_significant_token::<D>(); // AS
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBegin) {
      self.parse_routine_begin_end_block::<D>();
    }
  }

  /// [Backbone] Parse prefix modifiers before `TRIGGER`, e.g `OR REPLACE`, `CONSTRAINT`, `TEMP`
  #[inline]
  pub fn parse_create_trigger_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `TRIGGER`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_trigger_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-`ON table` properties for `CREATE TRIGGER`, e.g `REFERENCING`, `DEFERRABLE`
  #[inline]
  pub fn parse_create_trigger_post_on<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Backbone] Parse trigger timing via dispatch, e.g `BEFORE`, `AFTER`, `INSTEAD OF`
  #[inline]
  pub fn parse_create_trigger_timing<D: DialectParser>(&mut self, timing: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(timing);
  }

  /// [Backbone] Parse trigger events via dispatch, e.g `INSERT`, `UPDATE`, `DELETE`
  ///
  /// Events can be OR-separated: `INSERT OR UPDATE OR DELETE`
  #[inline]
  pub fn parse_create_trigger_events<D: DialectParser>(&mut self, events: &SyntaxDispatchTable) {
    while let Some((entry, matched_count)) = events.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
      // Continue if OR-separated
      if !self.eat_if::<D>(OreqlSyntaxKind::KeywordOr) {
        break;
      }
    }
  }

  /// [Dispatch handler] Trigger event: eats the event keyword and optional `OF col1, col2, ...`
  #[inline]
  pub(crate) fn parse_trigger_event<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordInsert
        | OreqlSyntaxKind::KeywordUpdate
        | OreqlSyntaxKind::KeywordDelete
        | OreqlSyntaxKind::KeywordTruncate
    ));
    self.eat_next_significant_token::<D>(); // INSERT | UPDATE | DELETE | TRUNCATE
    // Optional OF column_name, ... after UPDATE
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordOf) {
      self.parse_comma_separated_identifiers::<D>();
    }
  }

  /// Synchronize past unexpected tokens after trigger events until `ON` keyword
  #[inline]
  fn synchronize_trigger_to_on<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |kind| kind == OreqlSyntaxKind::KeywordOn,
    );
  }
}

#[cfg(test)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_trigger_before_insert() {
    assert_tree!(
      "CREATE TRIGGER trg BEFORE INSERT ON t EXECUTE FUNCTION f()",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (Whitespace " ")
  (KeywordBefore "BEFORE")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "f"))
  (LParen "(")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_trigger_after_update_delete() {
    assert_tree!(
      "CREATE TRIGGER trg AFTER UPDATE OR DELETE ON t FOR EACH ROW EXECUTE FUNCTION f()",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (Whitespace " ")
  (KeywordAfter "AFTER")
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "EACH")
  (Whitespace " ")
  (KeywordRow "ROW")
  (Whitespace " ")
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "f"))
  (LParen "(")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_trigger() {
    assert_tree!(
      "CREATE TRIGGER trg AFTER INSERT ON t EXECUTE FUNCTION f()",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (Whitespace " ")
  (KeywordAfter "AFTER")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "f"))
  (LParen "(")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_trigger_if_not_exists_begin_end() {
    assert_tree!(
      "CREATE TEMP TRIGGER IF NOT EXISTS trg AFTER INSERT ON t BEGIN SELECT 1; END",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (Whitespace " ")
  (Identifier "trg")
  (Whitespace " ")
  (KeywordAfter "AFTER")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
    );
  }
}
