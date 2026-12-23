//! Session and routine command parsers: `SET`, `USE`, `DESCRIBE`, `CALL`, `SAVEPOINT`, `RELEASE`, `DECLARE`

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse `SET [1] { special_form | variable { = | := | TO } value [, ...] }`
  ///
  /// - [1] prefix modifiers, e.g `SESSION`, `LOCAL`, `GLOBAL`
  #[inline]
  pub fn parse_set_statement<D: DialectParser>(&mut self, config: &SetConfig<'_>) {
    self.builder.start_node();
    // Consume leading `SET` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.eat_next_significant_token::<D>();

    // Parse optional scope prefix modifiers via dispatch table
    D::parse_set_prefix_modifier(self);

    // Dispatch dialect-specific special SET forms (e.g `SET TRANSACTION ...`, `SET TIME ZONE ...`, `SET NAMES ...`)
    if let Some((entry, matched_count)) = config.special_forms.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
      self.builder.finish_node(OreqlSyntaxKind::SetStatement);
      return;
    }

    // Parse comma-separated variable assignments
    loop {
      let lhs_checkpoint = self.builder.checkpoint();
      D::parse_identifier(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Dot) {
        self.builder.start_node_at(lhs_checkpoint);
        while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
          D::parse_identifier(self);
        }
        self.builder.finish_node(OreqlSyntaxKind::DotExpression);
      }
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Eq | OreqlSyntaxKind::ColonEq | OreqlSyntaxKind::KeywordTo
      ) {
        self.eat_next_significant_token::<D>();
        D::parse_expression(self);
      }
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::SetStatement);
  }

  /// [Backbone] Parse prefix modifiers after `SET`, e.g `SESSION`, `LOCAL`, `GLOBAL`
  #[inline]
  pub fn parse_set_prefix_modifier<D: DialectParser>(&mut self, modifiers: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse `USE [1] target`
  ///
  /// - [1] optional object kind, e.g `DATABASE`, `SCHEMA`, `WAREHOUSE`, `ROLE`
  #[inline]
  pub fn parse_use_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume leading `USE` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUse));
    self.eat_next_significant_token::<D>();
    // Parse optional object kind and target reference
    D::parse_use_prefix_modifier(self);
    D::parse_name_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::UseStatement);
  }

  /// [Backbone] Parse optional object kind after `USE`, e.g `DATABASE`, `SCHEMA`
  #[inline]
  pub fn parse_use_prefix_modifier<D: DialectParser>(
    &mut self,
    object_kinds: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(object_kinds);
  }

  /// [Backbone] Parse `DESCRIBE [1] target` or `DESC [1] target`
  ///
  /// - [1] options and object kinds, e.g `EXTENDED`, `FORMATTED`, `TABLE`, `VIEW`, `SCHEMA`, `DATABASE`
  #[inline]
  pub fn parse_describe_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `DESCRIBE` or `DESC` keyword
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordDescribe | OreqlSyntaxKind::KeywordDesc
    ));
    self.eat_next_significant_token::<D>();
    // Parse optional options/object kind and target reference
    D::parse_describe_prefix_modifier(self);
    D::parse_name_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::DescribeStatement);
  }

  /// [Backbone] Parse options/object kinds after `DESCRIBE`/`DESC`
  #[inline]
  pub fn parse_describe_prefix_modifier<D: DialectParser>(
    &mut self,
    options: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(options);
  }

  /// [Backbone] Parse `CALL procedure(args)`
  #[inline]
  pub fn parse_call_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `CALL` keyword and procedure reference
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCall));
    self.eat_next_significant_token::<D>();
    D::parse_name_reference(self);
    // Parse optional parenthesized argument list
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_expression_list::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::CallStatement);
  }

  /// [Backbone] Parse `SAVEPOINT name`
  #[inline]
  pub fn parse_savepoint_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSavepoint));
    self.eat_next_significant_token::<D>(); // SAVEPOINT
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::SavepointStatement);
  }

  /// [Backbone] Parse `RELEASE [SAVEPOINT] name`
  #[inline]
  pub fn parse_release_savepoint_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRelease));
    self.eat_next_significant_token::<D>(); // RELEASE
    self.eat_if::<D>(OreqlSyntaxKind::KeywordSavepoint);
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::ReleaseSavepointStatement);
  }

  /// [Backbone] Parse `LISTEN channel`
  #[inline]
  pub fn parse_listen_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordListen));
    self.eat_next_significant_token::<D>(); // LISTEN
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::ListenStatement);
  }

  /// [Backbone] Parse `NOTIFY channel [, 'payload']`
  #[inline]
  pub fn parse_notify_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordNotify));
    self.eat_next_significant_token::<D>(); // NOTIFY
    D::parse_identifier(self);
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::NotifyStatement);
  }

  /// [Backbone] Parse `OPEN cursor_name` - ISO SQL cursor management (F431)
  #[inline]
  pub fn parse_open_cursor_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOpen));
    self.eat_next_significant_token::<D>(); // OPEN
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::OpenStatement);
  }

  /// [Backbone] Parse `CLOSE cursor_name` - ISO SQL cursor management (F431)
  #[inline]
  pub fn parse_close_cursor_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordClose));
    self.eat_next_significant_token::<D>(); // CLOSE
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::CloseStatement);
  }

  /// [Backbone] Parse `SET CONSTRAINTS { ALL | name [, ...] } { DEFERRED | IMMEDIATE }`
  ///
  /// ISO SQL E141: deferred constraint checking
  #[inline]
  pub fn parse_set_constraints<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraints));
    self.eat_next_significant_token::<D>(); // CONSTRAINTS
    // ALL or comma-separated constraint names
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordAll) {
      loop {
        D::parse_name_reference(self);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    // DEFERRED or IMMEDIATE
    let kind = self.next_significant_kind::<D>();
    if matches!(
      kind,
      OreqlSyntaxKind::KeywordDeferred | OreqlSyntaxKind::KeywordImmediate
    ) {
      self.eat_next_significant_token::<D>();
    }
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `SET TIME ZONE { zone_value | LOCAL }`
  ///
  /// ISO SQL session context value function
  #[inline]
  pub fn parse_set_time_zone<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTime));
    self.eat_next_significant_token::<D>(); // TIME
    self.eat_next_significant_token::<D>(); // ZONE
    // Parse the time zone value or LOCAL
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordLocal) {
      D::parse_expression(self);
    }
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `SET SCHEMA schema_name`
  ///
  /// ISO SQL session context statement
  #[inline]
  pub fn parse_set_schema<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSchema));
    self.eat_next_significant_token::<D>(); // SCHEMA
    D::parse_expression(self);
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `SET TRANSACTION [ISOLATION LEVEL level] [READ WRITE|READ ONLY]`
  ///
  /// ISO SQL F111: isolation levels (READ UNCOMMITTED/READ COMMITTED/REPEATABLE READ/SERIALIZABLE)
  /// and access mode (READ WRITE/READ ONLY). Tokens consumed as identifiers in base dialect
  #[inline]
  pub fn parse_set_transaction_isolation<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTransaction));
    self.eat_next_significant_token::<D>(); // TRANSACTION

    // Consume comma-separated transaction characteristics as identifier tokens
    // e.g ISOLATION LEVEL SERIALIZABLE, READ ONLY, READ WRITE, REPEATABLE READ
    // Each characteristic may span multiple identifier tokens, so consume greedily
    loop {
      let mut ate_any = false;
      while self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        self.eat_next_significant_token::<D>();
        ate_any = true;
      }
      if !ate_any {
        break;
      }
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    // Note: the outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `PREPARE name AS statement` - ISO SQL dynamic SQL
  #[inline]
  pub fn parse_prepare_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPrepare));
    self.eat_next_significant_token::<D>(); // PREPARE
    D::parse_identifier(self);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    D::parse_statement(self);
    self.builder.finish_node(OreqlSyntaxKind::PrepareStatement);
  }

  /// [Backbone] Parse `DEALLOCATE [PREPARE] name` - ISO SQL dynamic SQL
  #[inline]
  pub fn parse_deallocate_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDeallocate));
    self.eat_next_significant_token::<D>(); // DEALLOCATE
    self.eat_if::<D>(OreqlSyntaxKind::KeywordPrepare);
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::DeallocateStatement);
  }

  /// [Backbone] Parse `CONNECT TO server [AS connection] [USER user]` - ISO SQL F731
  #[inline]
  pub fn parse_connect_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConnect));
    self.eat_next_significant_token::<D>(); // CONNECT
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTo);
    D::parse_expression(self); // server name or DEFAULT
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
      D::parse_expression(self); // connection name
    }
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordUser {
      self.eat_next_significant_token::<D>(); // USER
      D::parse_expression(self); // user spec
    }
    self.builder.finish_node(OreqlSyntaxKind::ConnectStatement);
  }

  /// [Backbone] Parse `DISCONNECT [connection | ALL | CURRENT | DEFAULT]` - ISO SQL F731
  #[inline]
  pub fn parse_disconnect_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDisconnect));
    self.eat_next_significant_token::<D>(); // DISCONNECT
    // Optional: ALL, DEFAULT, CURRENT (identifier), or connection name string
    let kind = self.next_significant_kind::<D>();
    if matches!(
      kind,
      OreqlSyntaxKind::KeywordAll | OreqlSyntaxKind::KeywordDefault
    ) || kind.is_can_be_identifier_group()
      || matches!(kind, OreqlSyntaxKind::StringLiteral)
    {
      D::parse_expression(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::DisconnectStatement);
  }

  /// [Backbone] Parse `GET [CURRENT | STACKED] DIAGNOSTICS item [, ...]` - ISO SQL
  #[inline]
  pub fn parse_get_diagnostics_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // consume GET
    self.eat_next_significant_token::<D>();
    // Consume optional CURRENT or STACKED before DIAGNOSTICS
    if self.next_significant_kind::<D>() != OreqlSyntaxKind::KeywordDiagnostics {
      self.eat_next_significant_token::<D>(); // CURRENT or STACKED
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordDiagnostics);
    // Parse comma-separated diagnostic items: target = item_name
    loop {
      D::parse_expression(self);
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::GetDiagnosticsStatement);
  }

  /// [Backbone] Parse SET CATALOG catalog_name - ISO SQL
  #[inline]
  pub fn parse_set_catalog<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCatalog));
    self.eat_next_significant_token::<D>(); // CATALOG
    D::parse_expression(self);
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse SET SESSION CHARACTERISTICS AS TRANSACTION ... - ISO SQL
  #[inline]
  pub fn parse_set_session_characteristics<D: DialectParser>(&mut self) {
    // SESSION already consumed by prefix modifier dispatch
    // Now at CHARACTERISTICS
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCharacteristics));
    self.eat_next_significant_token::<D>(); // CHARACTERISTICS
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    self.eat_next_significant_token::<D>(); // TRANSACTION (consume greedily as identifiers)
    // Consume transaction characteristic list
    loop {
      let mut ate_any = false;
      while self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        self.eat_next_significant_token::<D>();
        ate_any = true;
      }
      if !ate_any {
        break;
      }
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }

  /// [Backbone] Parse SET SESSION AUTHORIZATION user_value - ISO SQL
  #[inline]
  pub fn parse_set_session_authorization<D: DialectParser>(&mut self) {
    // SESSION already consumed by prefix modifier dispatch
    // Now at AUTHORIZATION
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAuthorization));
    self.eat_next_significant_token::<D>(); // AUTHORIZATION
    D::parse_expression(self);
  }

  /// [Backbone] Parse `SET NAMES charset_name [COLLATE collation_name]` - ISO SQL E021 / MySQL extension
  #[inline]
  pub fn parse_set_names<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordNames));
    self.eat_next_significant_token::<D>(); // NAMES
    D::parse_expression(self); // charset name
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordCollate {
      self.eat_next_significant_token::<D>(); // COLLATE
      D::parse_expression(self); // collation name
    }
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `SET PATH path_specification` - ISO SQL session path
  #[inline]
  pub fn parse_set_path<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPath));
    self.eat_next_significant_token::<D>(); // PATH
    D::parse_expression(self);
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `SET ROLE { role_name | NONE | ALL [EXCEPT role_name [, ...]] }` - ISO SQL
  #[inline]
  pub fn parse_set_role<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRole));
    self.eat_next_significant_token::<D>(); // ROLE
    // NONE or role name or ALL [EXCEPT ...] - NONE is an identifier in this context
    D::parse_expression(self);
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `SET CONNECTION connection_name` - ISO SQL F731
  #[inline]
  pub fn parse_set_connection<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConnection));
    self.eat_next_significant_token::<D>(); // CONNECTION
    D::parse_expression(self); // connection name
    // Note: outer parse_set_statement wraps everything in SetStatement
  }

  /// [Backbone] Parse `RETURN [expr]` - ISO SQL routine return statement
  #[inline]
  pub fn parse_return_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReturn));
    self.eat_next_significant_token::<D>(); // RETURN
    // Optional return value expression
    let kind = self.next_significant_kind::<D>();
    if !matches!(
      kind,
      OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::KeywordEnd
        | OreqlSyntaxKind::CustomStatementDelimiter
    ) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::ReturnStatement);
  }

  /// [Backbone] Parse `SIGNAL condition_name [SET item = value [, ...]]` - ISO SQL condition handling
  #[inline]
  pub fn parse_signal_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSignal));
    self.eat_next_significant_token::<D>(); // SIGNAL
    D::parse_identifier(self); // condition name or SQLSTATE value
    // Optional: SET diagnostic_item = simple_value [, ...]
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordSet {
      self.eat_next_significant_token::<D>(); // SET
      loop {
        D::parse_identifier(self); // item name
        self.eat_if::<D>(OreqlSyntaxKind::Eq);
        D::parse_expression(self); // value
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::SignalStatement);
  }

  /// [Backbone] Parse `RESIGNAL [condition_name] [SET item = value [, ...]]` - ISO SQL condition handling
  #[inline]
  pub fn parse_resignal_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordResignal));
    self.eat_next_significant_token::<D>(); // RESIGNAL
    // Optional condition name - exclude SET which introduces the diagnostics items clause
    let next = self.next_significant_kind::<D>();
    if next.is_can_be_identifier_group() && next != OreqlSyntaxKind::KeywordSet {
      D::parse_identifier(self);
    }
    // Optional: SET diagnostic_item = simple_value [, ...]
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordSet {
      self.eat_next_significant_token::<D>(); // SET
      loop {
        D::parse_identifier(self); // item name
        self.eat_if::<D>(OreqlSyntaxKind::Eq);
        D::parse_expression(self); // value
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::ResignalStatement);
  }

  /// [Backbone] Parse `DECLARE name [AS] data_type [DEFAULT expr | = expr]` or `DECLARE name CURSOR [FOR query]`
  #[inline]
  pub fn parse_declare_statement<D: DialectParser>(&mut self) {
    // Peek at the second significant token to detect DECLARE {action} HANDLER FOR ... form
    // The handler action word (CONTINUE/EXIT/UNDO) tokenizes as an identifier, then HANDLER is a keyword
    if self.peek_nth_significant_token::<D>(2).kind == OreqlSyntaxKind::KeywordHandler {
      D::parse_declare_handler_statement(self);
      return;
    }

    self.builder.start_node();
    // Consume `DECLARE` keyword and variable/cursor name
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDeclare));
    self.eat_next_significant_token::<D>();
    D::parse_identifier(self);

    // Dispatch between cursor, condition, or variable declaration
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordSensitive
        | OreqlSyntaxKind::KeywordInsensitive
        | OreqlSyntaxKind::KeywordAsensitive
    ) {
      // Optional sensitivity: SENSITIVE | INSENSITIVE | ASENSITIVE - ISO SQL F431
      self.eat_next_significant_token::<D>();
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordNo) {
      // NO SCROLL - ISO SQL scrollability
      self.eat_if::<D>(OreqlSyntaxKind::KeywordScroll);
    } else {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordScroll);
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordCursor) {
      // DECLARE name [attrs] CURSOR [FOR query] - ISO SQL cursor declaration
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
        D::parse_dml_query_statement(self);
      }
    } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordCondition) {
      // DECLARE name CONDITION [FOR SQLSTATE ['VALUE'] 'sqlstate_value'] - ISO SQL PSM
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
        // SQLSTATE tokenizes as identifier - consume it optionally
        // then consume optional VALUE keyword and the SQLSTATE string/number literal
        if self
          .next_significant_kind::<D>()
          .is_can_be_identifier_group()
        {
          self.eat_next_significant_token::<D>(); // SQLSTATE (or condition name)
          // Optional VALUE keyword after SQLSTATE
          self.eat_if::<D>(OreqlSyntaxKind::KeywordValue);
        }
        if matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::String | OreqlSyntaxKind::Number
        ) {
          self.eat_next_significant_token::<D>();
        }
      }
    } else {
      loop {
        self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
        D::parse_data_type(self);
        if self.eat_if::<D>(OreqlSyntaxKind::KeywordDefault)
          || self.eat_if::<D>(OreqlSyntaxKind::Eq)
        {
          D::parse_expression(self);
        }
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
        D::parse_identifier(self);
      }
    }

    self.builder.finish_node(OreqlSyntaxKind::DeclareStatement);
  }
}

#[derive(Clone, Copy)]
pub struct SetConfig<'a> {
  pub special_forms: &'a SyntaxDispatchTable,
}

impl SetConfig<'static> {
  /// Construct a `SetConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      special_forms: &config.set_special_forms,
    }
  }
}
