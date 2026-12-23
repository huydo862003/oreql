//! ISO SQL PSM (Persistent Stored Modules) control-flow parsers:
//! `IF`, `WHILE`, `LOOP`, `REPEAT`, `ITERATE`, `LEAVE`, `DECLARE HANDLER`

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// [Backbone] Parse `IF cond THEN stmts [ELSEIF cond THEN stmts]... [ELSE stmts] END IF`
  /// ISO SQL PSM conditional statement
  pub fn parse_if_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf));
    self.eat_next_significant_token::<D>(); // IF

    // Condition and THEN
    D::parse_expression(self);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordThen);

    // Parse body statements until ELSEIF/ELSIF/ELSE/END IF
    self.parse_psm_body_until::<D>(&[
      OreqlSyntaxKind::KeywordElseif,
      OreqlSyntaxKind::KeywordElsif,
      OreqlSyntaxKind::KeywordElse,
      OreqlSyntaxKind::KeywordEnd,
    ]);

    // Parse ELSEIF/ELSIF branches
    loop {
      let next = self.next_significant_kind::<D>();
      if next == OreqlSyntaxKind::KeywordElseif || next == OreqlSyntaxKind::KeywordElsif {
        self.eat_next_significant_token::<D>(); // ELSEIF / ELSIF
        D::parse_expression(self);
        self.eat_if::<D>(OreqlSyntaxKind::KeywordThen);
        self.parse_psm_body_until::<D>(&[
          OreqlSyntaxKind::KeywordElseif,
          OreqlSyntaxKind::KeywordElsif,
          OreqlSyntaxKind::KeywordElse,
          OreqlSyntaxKind::KeywordEnd,
        ]);
      } else {
        break;
      }
    }

    // Parse ELSE branch
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordElse) {
      self.parse_psm_body_until::<D>(&[OreqlSyntaxKind::KeywordEnd]);
    }

    // Consume END IF
    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordIf);

    self.builder.finish_node(OreqlSyntaxKind::IfThenStatement);
  }

  /// [Backbone] Parse `WHILE cond DO stmts END WHILE` - ISO SQL PSM loop
  pub fn parse_while_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhile));
    self.eat_next_significant_token::<D>(); // WHILE

    D::parse_expression(self);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordDo);

    self.parse_psm_body_until::<D>(&[OreqlSyntaxKind::KeywordEnd]);

    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordWhile);

    self.builder.finish_node(OreqlSyntaxKind::WhileStatement);
  }

  /// [Backbone] Parse `LOOP stmts END LOOP` - ISO SQL PSM unconditional loop
  pub fn parse_loop_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLoop));
    self.eat_next_significant_token::<D>(); // LOOP

    self.parse_psm_body_until::<D>(&[OreqlSyntaxKind::KeywordEnd]);

    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordLoop);

    self.builder.finish_node(OreqlSyntaxKind::LoopStatement);
  }

  /// [Backbone] Parse `REPEAT stmts UNTIL cond END REPEAT` - ISO SQL PSM post-test loop
  pub fn parse_repeat_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRepeat));
    self.eat_next_significant_token::<D>(); // REPEAT

    self.parse_psm_body_until::<D>(&[OreqlSyntaxKind::KeywordUntil]);

    self.eat_if::<D>(OreqlSyntaxKind::KeywordUntil);
    D::parse_expression(self);

    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordRepeat);

    self.builder.finish_node(OreqlSyntaxKind::RepeatStatement);
  }

  /// [Backbone] Parse `ITERATE label` - ISO SQL PSM: restart current loop iteration
  pub fn parse_iterate_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIterate));
    self.eat_next_significant_token::<D>(); // ITERATE
    // Optional label - any identifier-like token
    if self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      D::parse_identifier(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::IterateStatement);
  }

  /// [Backbone] Parse `LEAVE label` - ISO SQL PSM: exit current loop or BEGIN block
  pub fn parse_leave_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLeave));
    self.eat_next_significant_token::<D>(); // LEAVE
    // Optional label - any identifier-like token
    if self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      D::parse_identifier(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::LeaveStatement);
  }

  /// [Backbone] Parse `DECLARE {CONTINUE|EXIT|UNDO} HANDLER FOR condition handler_body`
  /// ISO SQL PSM exception handler declaration
  pub fn parse_declare_handler_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDeclare));
    self.eat_next_significant_token::<D>(); // DECLARE

    // Handler action type: CONTINUE, EXIT, or UNDO (may tokenize as identifiers)
    if self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      self.eat_next_significant_token::<D>();
    }

    self.eat_if::<D>(OreqlSyntaxKind::KeywordHandler);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordFor);

    // Condition: SQLSTATE 'value', SQLWARNING, NOT FOUND, SQLEXCEPTION, or condition name
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordNot) {
      // NOT FOUND
      if self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        self.eat_next_significant_token::<D>(); // FOUND
      }
    } else {
      D::parse_identifier(self);
      // If SQLSTATE, consume the state value
      if self.next_significant_kind::<D>() == OreqlSyntaxKind::String {
        self.eat_next_significant_token::<D>();
      }
    }

    // Handler body - a single statement
    D::parse_statement(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::DeclareHandlerStatement);
  }

  /// [Backbone] Parse `CASE [val] WHEN cond THEN stmts... [ELSE stmts] END CASE`
  /// ISO SQL PSM searched/simple case statement
  pub fn parse_case_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCase));
    self.eat_next_significant_token::<D>(); // CASE

    // Optional simple-case operand (not present if next token is WHEN or END)
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordWhen | OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Eof
    ) {
      D::parse_expression(self);
    }

    // WHEN ... THEN stmts... branches
    while self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhen) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // WHEN
      D::parse_expression(self);
      self.eat_if::<D>(OreqlSyntaxKind::KeywordThen);
      self.parse_psm_body_until::<D>(&[
        OreqlSyntaxKind::KeywordWhen,
        OreqlSyntaxKind::KeywordElse,
        OreqlSyntaxKind::KeywordEnd,
      ]);
      self.builder.finish_node(OreqlSyntaxKind::WhenClause);
    }

    // Optional ELSE branch
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordElse) {
      self.parse_psm_body_until::<D>(&[OreqlSyntaxKind::KeywordEnd]);
    }

    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordCase);

    self.builder.finish_node(OreqlSyntaxKind::CaseStatement);
  }

  /// Parse PSM statement body until one of the given terminator tokens appears
  fn parse_psm_body_until<D: DialectParser>(&mut self, terminators: &[OreqlSyntaxKind]) {
    loop {
      let next = self.next_significant_kind::<D>();
      if next == OreqlSyntaxKind::Eof
        || next == OreqlSyntaxKind::CustomStatementDelimiter
        || terminators.contains(&next)
      {
        break;
      }
      if next == OreqlSyntaxKind::Semicolon {
        self.eat_next_significant_token::<D>();
        continue;
      }
      D::parse_statement(self);
    }
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse `BEGIN [ATOMIC] stmts END` - ISO SQL T151 compound statement
  pub fn parse_compound_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBegin));
    self.eat_next_significant_token::<D>(); // BEGIN
    // Optional ATOMIC keyword (ISO SQL T151)
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAtomic);
    self.parse_psm_body_until::<D>(&[OreqlSyntaxKind::KeywordEnd]);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.builder.finish_node(OreqlSyntaxKind::CompoundStatement);
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse `FOR var AS [cursor CURSOR FOR] select DO stmts END FOR`
  /// ISO SQL PSM cursor for-loop
  pub fn parse_for_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFor));
    self.eat_next_significant_token::<D>(); // FOR

    // Loop variable name
    if self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      D::parse_identifier(self);
    }

    // AS [cursor_name CURSOR FOR] select_stmt
    // Use parse_dml_query_statement (not parse_statement) to avoid the statement-level
    // trailing-token synchronizer from consuming DO as a spurious trailing token
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
      // Check for named cursor form: cursor_name CURSOR FOR select_stmt
      if self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        self.eat_next_significant_token::<D>(); // cursor name
        if self.eat_if::<D>(OreqlSyntaxKind::KeywordCursor) {
          self.eat_if::<D>(OreqlSyntaxKind::KeywordFor);
          D::parse_dml_query_statement(self);
        }
        // else: identifier was consumed but not a cursor - this is an unusual error case
      } else {
        // Inline SELECT statement body
        D::parse_dml_query_statement(self);
      }
    }

    self.eat_if::<D>(OreqlSyntaxKind::KeywordDo);

    self.parse_psm_body_until::<D>(&[OreqlSyntaxKind::KeywordEnd]);

    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordFor);

    self.builder.finish_node(OreqlSyntaxKind::ForStatement);
  }
}
