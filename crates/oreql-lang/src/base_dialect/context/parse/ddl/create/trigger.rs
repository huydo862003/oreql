//! Backbone parsing methods for `CREATE TRIGGER`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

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

    // Trigger name (may be schema-qualified, e.g dbo.tr_instead)
    D::parse_identifier(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
      D::parse_identifier(self);
    }

    // [3] Post-name properties via dispatch: timing and events
    D::parse_create_trigger_post_name(self);

    // Recover unexpected tokens between post-name and ON keyword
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
      D::parse_name_reference(self);
    }

    // [4] Post-ON properties via dispatch: FOR EACH ROW, WHEN, REFERENCING, etc
    D::parse_create_trigger_post_on(self);

    // Trigger body via dispatch table (`EXECUTE ...`, `BEGIN ... END`, `AS BEGIN ... END`)
    D::parse_create_trigger_body(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTriggerStatement);
  }

  /* Dispatch handlers */

  /// [Backbone] Parse trigger body via dispatch table, e.g `EXECUTE FUNCTION ...`, `BEGIN ... END`, `AS BEGIN ... END`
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

  /// [Dispatch handler] Parse `EXECUTE {FUNCTION|PROCEDURE} func_name(args)` trigger body, wraps in `TriggerExecuteClause`
  pub(crate) fn parse_trigger_execute_body<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExecute));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // EXECUTE
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordFunction) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordProcedure);
    }
    D::parse_name_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_expression_list::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::TriggerExecuteClause);
  }

  /// [Dispatch handler] Parse `AS BEGIN ... END` trigger body (T-SQL)
  pub(crate) fn parse_trigger_as_begin_body<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAs));
    self.eat_next_significant_token::<D>(); // AS
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBegin) {
      self.parse_routine_begin_end_block::<D>();
    }
  }

  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `TRIGGER`, e.g `OR REPLACE`, `CONSTRAINT`, `TEMP`
  pub fn parse_create_trigger_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `TRIGGER`, e.g `IF NOT EXISTS`
  pub fn parse_create_trigger_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-`ON table` properties for `CREATE TRIGGER`, e.g `REFERENCING`, `DEFERRABLE`
  pub fn parse_create_trigger_post_on<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Backbone] Parse post-name properties for CREATE TRIGGER via dispatch
  pub fn parse_create_trigger_post_name<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Dispatch handler] Parse trigger timing, wraps in `TriggerTiming`
  pub(crate) fn parse_trigger_timing<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // BEFORE | AFTER
    // Handle INSTEAD OF (two tokens)
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOf) {
      self.eat_next_significant_token::<D>(); // OF
    }
    self.builder.finish_node(OreqlSyntaxKind::TriggerTiming);
  }

  /// [Dispatch handler] Parse trigger event(s), wraps each in `TriggerEvent`
  ///
  /// Handles OR-separated events: `INSERT OR UPDATE OF col1, col2 OR DELETE`
  pub(crate) fn parse_trigger_event<D: DialectParser>(&mut self) {
    loop {
      self.builder.start_node();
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
      self.builder.finish_node(OreqlSyntaxKind::TriggerEvent);
      // Continue if OR-separated
      if !self.eat_if::<D>(OreqlSyntaxKind::KeywordOr) {
        break;
      }
    }
  }

  /// [Dispatch handler] Parse trigger granularity (`FOR EACH ROW | FOR EACH STATEMENT`), wraps in `GranularityClause`
  pub(crate) fn parse_trigger_granularity<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFor));
    self.eat_next_significant_token::<D>(); // FOR
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordEach) {
      self.eat_next_significant_token::<D>(); // EACH
    } else {
      let each_text = self.peek_next_significant_token::<D>().string;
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
    self.builder.finish_node(OreqlSyntaxKind::GranularityClause);
  }

  /// Synchronize past unexpected tokens after trigger events until `ON` keyword
  /// [Dispatch handler] Parse trigger WHEN condition - ISO SQL trigger filter predicate
  pub(crate) fn parse_trigger_when_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhen));
    self.eat_next_significant_token::<D>(); // WHEN
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::WhenClause);
  }

  /// [Dispatch handler] Parse REFERENCING clause - ISO SQL F111 transition variable names
  /// Handles: REFERENCING OLD ROW AS alias NEW ROW AS alias (and TABLE variants)
  /// OLD and NEW are identifiers (not reserved keywords), ROW/TABLE/AS are keywords
  pub(crate) fn parse_trigger_referencing_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReferencing));
    self.eat_next_significant_token::<D>(); // REFERENCING
    // Consume tokens until we reach a known clause start: FOR, WHEN, BEGIN, EXECUTE, AS
    // OLD and NEW are identifiers; ROW/TABLE/AS are keywords
    loop {
      match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::KeywordFor
        | OreqlSyntaxKind::KeywordWhen
        | OreqlSyntaxKind::KeywordBegin
        | OreqlSyntaxKind::KeywordExecute
        | OreqlSyntaxKind::Eof => break,
        OreqlSyntaxKind::KeywordRow
        | OreqlSyntaxKind::KeywordTable
        | OreqlSyntaxKind::KeywordAs => {
          self.eat_next_significant_token::<D>();
        }
        _ => {
          // OLD, NEW, or alias identifier
          D::parse_identifier(self);
        }
      }
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::TriggerReferencingClause);
  }

  fn synchronize_trigger_to_on<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |kind| kind == OreqlSyntaxKind::KeywordOn,
    );
  }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_trigger_before_insert__should_parse() {
    assert_tree!(
      "CREATE TRIGGER trg BEFORE INSERT ON t EXECUTE FUNCTION f()",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (TriggerTiming
    (Whitespace " ")
    (KeywordBefore "BEFORE"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "f")
    (LParen "(")
    (RParen ")")))"#
    );
  }

  #[test]
  fn create_trigger_after_update_delete__should_parse() {
    assert_tree!(
      "CREATE TRIGGER trg AFTER UPDATE OR DELETE ON t FOR EACH ROW EXECUTE FUNCTION f()",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordUpdate "UPDATE"))
  (Whitespace " ")
  (KeywordOr "OR")
  (TriggerEvent
    (Whitespace " ")
    (KeywordDelete "DELETE"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (GranularityClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordEach "EACH")
    (Whitespace " ")
    (KeywordRow "ROW"))
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "f")
    (LParen "(")
    (RParen ")")))"#
    );
  }

  #[test]
  fn create_trigger__should_parse() {
    assert_tree!(
      "CREATE TRIGGER trg AFTER INSERT ON t EXECUTE FUNCTION f()",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TriggerExecuteClause
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "f")
    (LParen "(")
    (RParen ")")))"#
    );
  }

  #[test]
  fn create_trigger_if_not_exists_begin_end__should_parse() {
    assert_tree!(
      "CREATE TEMP TRIGGER IF NOT EXISTS trg AFTER INSERT ON t BEGIN SELECT 1; END",
      r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemp "TEMP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "trg")
  (TriggerTiming
    (Whitespace " ")
    (KeywordAfter "AFTER"))
  (TriggerEvent
    (Whitespace " ")
    (KeywordInsert "INSERT"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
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
