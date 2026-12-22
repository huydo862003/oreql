//! Dispatch-table leaf handlers for `ALTER TABLE` actions

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] `ADD [COLUMN] [IF NOT EXISTS] name type [constraints]`
  pub(crate) fn parse_alter_table_add_column<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAdd));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ADD
    self.eat_if::<D>(OreqlSyntaxKind::KeywordColumn); // optional COLUMN
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf) {
      self.parse_if_not_exists_clause::<D>();
    }
    D::parse_non_cta_column_definition(self);
    // Recover unexpected tokens to next ALTER action keyword or statement end
    self.synchronize_alter_to_next_action::<D>();
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableAddColumnClause);
  }

  /// [Dispatch handler] `ADD PERIOD FOR SYSTEM_TIME (begin_col, end_col)` - ISO SQL T151
  pub(crate) fn parse_alter_table_add_period<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAdd));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ADD
    // Parse PERIOD FOR SYSTEM_TIME (begin_col, end_col) using the shared create-table handler
    self.parse_period_for_system_time::<D>();
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableAddPeriodClause);
  }

  /// [Dispatch handler] `ADD CONSTRAINT name <constraint_body>`
  /// Parse `ADD PRIMARY KEY (cols)` / `ADD UNIQUE (cols)` / `ADD FOREIGN KEY ...` / `ADD CHECK (expr)` (without CONSTRAINT keyword)
  pub(crate) fn parse_alter_table_add_unnamed_constraint<D: DialectParser>(
    &mut self,
    table_constraints: &SyntaxDispatchTable,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAdd));
    self.eat_next_significant_token::<D>(); // ADD (flat, matches named constraint pattern)
    self.builder.start_node();
    // Dispatch constraint body (PRIMARY KEY, UNIQUE, FOREIGN KEY, CHECK)
    if let Some((entry, matched_count)) = table_constraints.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableAddConstraintClause);
  }

  pub(crate) fn parse_alter_table_add_constraint<D: DialectParser>(
    &mut self,
    table_constraints: &SyntaxDispatchTable,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAdd));
    self.eat_next_significant_token::<D>(); // ADD
    loop {
      self.builder.start_node();
      debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraint));
      self.eat_next_significant_token::<D>(); // CONSTRAINT
      D::parse_identifier(self);
      // Dispatch constraint body using the same table_constraints table as CREATE TABLE
      if let Some((entry, matched_count)) = table_constraints.match_prefix::<D>(self) {
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self);
        } else {
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
        }
        self
          .builder
          .finish_node(OreqlSyntaxKind::AlterTableAddConstraintClause);
      } else {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "PRIMARY KEY, UNIQUE, FOREIGN KEY, CHECK, or EXCLUDE",
          },
          start,
          end,
        );
        self
          .builder
          .finish_node(OreqlSyntaxKind::AlterTableAddConstraintClause);
        self.consume_alter_action_error::<D>();
        break;
      }
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Comma)
        && self.peek_nth_significant_token::<D>(1).kind == OreqlSyntaxKind::KeywordConstraint
      {
        self.eat_next_significant_token::<D>(); // ,
      } else {
        break;
      }
    }
  }

  /// [Dispatch handler] `DROP [COLUMN] [IF EXISTS] name [CASCADE|RESTRICT]`
  pub(crate) fn parse_alter_table_drop_column<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    self.eat_if::<D>(OreqlSyntaxKind::KeywordColumn); // optional COLUMN
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf) {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_identifier(self);
    // Optional CASCADE or RESTRICT
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableDropColumnClause);
  }

  /// [Dispatch handler] `DROP CONSTRAINT [IF EXISTS] name [CASCADE|RESTRICT]`
  pub(crate) fn parse_alter_table_drop_constraint<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraint));
    self.eat_next_significant_token::<D>(); // CONSTRAINT
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf) {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_identifier(self);
    // Optional CASCADE or RESTRICT
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableDropConstraintClause);
  }

  /// [Dispatch handler] `ALTER [COLUMN] name <action>`
  pub(crate) fn parse_alter_table_alter_column<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAlter | OreqlSyntaxKind::KeywordModify | OreqlSyntaxKind::Identifier
    ));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ALTER or MODIFY
    self.eat_if::<D>(OreqlSyntaxKind::KeywordColumn); // optional COLUMN
    D::parse_identifier(self);
    // Dispatch column action via backbone hook
    D::parse_alter_column_action(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableAlterColumnClause);
  }

  /// [Backbone] Parse ALTER COLUMN actions using dispatch table
  pub fn parse_alter_column_action<D: DialectParser>(&mut self, actions: &SyntaxDispatchTable) {
    if let Some((entry, matched_count)) = actions.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    } else {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "TYPE, SET DEFAULT, DROP DEFAULT, SET NOT NULL, or DROP NOT NULL",
        },
        start,
        end,
      );
      self.consume_alter_action_error::<D>();
    }
  }

  /// Parse bare `ALTER COLUMN col data_type [COLLATE ...] [NULL | NOT NULL]` (T-SQL)
  pub fn parse_alter_column_bare_type<D: DialectParser>(&mut self) {
    D::parse_data_type(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordCollate) {
      D::parse_identifier(self);
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordNot) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordNull,
        OreqlDiagnosticKind::ExpectedToken { expected: "NULL" },
      );
    } else {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordNull);
    }
  }

  /// [Dispatch handler] `SET DEFAULT expr`
  pub(crate) fn parse_alter_column_set_default<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SET
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDefault));
    self.eat_next_significant_token::<D>(); // DEFAULT
    D::parse_expression(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnSetDefault);
  }

  /// [Dispatch handler] `DROP DEFAULT`
  pub(crate) fn parse_alter_column_drop_default<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDefault));
    self.eat_next_significant_token::<D>(); // DEFAULT
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnDropDefault);
  }

  /// [Dispatch handler] `SET NOT NULL`
  pub(crate) fn parse_alter_column_set_not_null<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SET
    self.expect::<D>(
      OreqlSyntaxKind::KeywordNot,
      OreqlDiagnosticKind::ExpectedToken { expected: "NOT" },
    );
    self.expect::<D>(
      OreqlSyntaxKind::KeywordNull,
      OreqlDiagnosticKind::ExpectedToken { expected: "NULL" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnSetNotNull);
  }

  /// [Dispatch handler] `DROP NOT NULL`
  pub(crate) fn parse_alter_column_drop_not_null<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    self.expect::<D>(
      OreqlSyntaxKind::KeywordNot,
      OreqlDiagnosticKind::ExpectedToken { expected: "NOT" },
    );
    self.expect::<D>(
      OreqlSyntaxKind::KeywordNull,
      OreqlDiagnosticKind::ExpectedToken { expected: "NULL" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnDropNotNull);
  }

  /// [Dispatch handler] `SET GENERATED {ALWAYS | BY DEFAULT}` - ISO SQL F386 set identity generation type
  pub(crate) fn parse_alter_column_set_generated<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SET
    self.eat_next_significant_token::<D>(); // GENERATED
    // Consume ALWAYS or BY DEFAULT
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAlways) {
      // ALWAYS consumed
    } else {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordBy);
      self.eat_if::<D>(OreqlSyntaxKind::KeywordDefault);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnSetGenerated);
  }

  /// [Dispatch handler] `DROP IDENTITY` - ISO SQL F384 drop identity property
  pub(crate) fn parse_alter_column_drop_identity<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    self.eat_next_significant_token::<D>(); // IDENTITY
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnDropIdentity);
  }

  /// [Dispatch handler] `DROP EXPRESSION` - ISO SQL F385 drop generated expression
  pub(crate) fn parse_alter_column_drop_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    self.eat_next_significant_token::<D>(); // EXPRESSION
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnDropExpression);
  }

  /// [Dispatch handler] `COMMENT 'text'`: column comment in ALTER COLUMN context
  pub(crate) fn parse_alter_column_comment<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordComment));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // COMMENT
    D::parse_expression(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnComment);
  }

  /// [Dispatch handler] `FIRST`: column position in ALTER COLUMN context
  pub(crate) fn parse_alter_column_first<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFirst));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // FIRST
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnPosition);
  }

  /// [Dispatch handler] `AFTER col`: column position in ALTER COLUMN context
  pub(crate) fn parse_alter_column_after<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAfter));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // AFTER
    D::parse_identifier(self); // col name
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterColumnPosition);
  }

  /// [Dispatch handler] `[SET DATA] TYPE type [USING expr]`
  pub(crate) fn parse_alter_column_type<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Eat SET DATA TYPE or just TYPE
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordSet) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordData,
        OreqlDiagnosticKind::ExpectedToken { expected: "DATA" },
      );
      self.expect::<D>(
        OreqlSyntaxKind::KeywordType,
        OreqlDiagnosticKind::ExpectedToken { expected: "TYPE" },
      );
    } else {
      debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordType));
      self.eat_next_significant_token::<D>(); // TYPE
    }
    D::parse_data_type(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::AlterColumnType);
  }

  /// [Dispatch handler] `RENAME [TO|AS] name`
  pub(crate) fn parse_alter_table_rename<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRename));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // RENAME
    // Optional TO or AS (high-consensus keywords, eaten directly)
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordTo) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    }
    D::parse_name_reference(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableRenameClause);
  }

  /// [Dispatch handler] `RENAME COLUMN old TO new`
  pub(crate) fn parse_alter_table_rename_column<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRename));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // RENAME
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordColumn));
    self.eat_next_significant_token::<D>(); // COLUMN
    D::parse_identifier(self);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordTo,
      OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
    );
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableRenameColumnClause);
  }

  /// [Dispatch handler] `SET (property = value, ...)` or `SET SCHEMA name` / `SET TABLESPACE name` etc
  pub(crate) fn parse_alter_table_set<D: DialectParser>(
    &mut self,
    set_options: &SyntaxDispatchTable,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.eat_next_significant_token::<D>(); // SET
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.eat_next_significant_token::<D>(); // (
      loop {
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
          || self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
        {
          break;
        }
        // key = value
        D::parse_identifier(self);
        self.expect::<D>(
          OreqlSyntaxKind::Eq,
          OreqlDiagnosticKind::ExpectedToken { expected: "=" },
        );
        D::parse_expression(self);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    } else {
      // Non-parenthesized SET forms via dispatch
      if let Some((entry, matched_count)) = set_options.match_prefix::<D>(self) {
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self);
        } else {
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
        }
      } else {
        // Unknown SET form, recover to next ALTER action
        self.synchronize_alter_to_next_action::<D>();
      }
    }
  }

  /// [Dispatch handler] `SET SCHEMA name` / `SET TABLESPACE name`: called after SET already eaten
  pub(crate) fn parse_alter_table_set_ident<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordSchema | OreqlSyntaxKind::KeywordTablespace
    ));
    self.eat_next_significant_token::<D>(); // SCHEMA / TABLESPACE
    D::parse_identifier(self);
  }

  /// [Dispatch handler] Full `SET SCHEMA name` from alter_object_actions (eats SET + SCHEMA + ident)
  pub(crate) fn parse_alter_set_schema<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SET
    self.eat_next_significant_token::<D>(); // SCHEMA
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSetSchemaClause);
  }

  /// [Dispatch handler] Full `SET TABLESPACE name` from alter_table_actions
  pub(crate) fn parse_alter_set_tablespace<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SET
    self.eat_next_significant_token::<D>(); // TABLESPACE
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSetTablespaceClause);
  }

  /// [Dispatch handler] Full `OWNER TO name` from alter_object_actions or alter_table_actions
  pub(crate) fn parse_alter_owner_to<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOwner));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // OWNER
    self.eat_next_significant_token::<D>(); // TO
    D::parse_name_reference(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterOwnerToClause);
  }

  /// [Dispatch handler] `ENABLE TRIGGER name` clause
  pub(crate) fn parse_alter_enable_trigger<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordEnable));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ENABLE
    self.eat_next_significant_token::<D>(); // TRIGGER
    D::parse_identifier(self); // trigger name or ALL
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterEnableTriggerClause);
  }

  /// [Dispatch handler] `DISABLE TRIGGER name` clause
  pub(crate) fn parse_alter_disable_trigger<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDisable));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DISABLE
    self.eat_next_significant_token::<D>(); // TRIGGER
    D::parse_identifier(self); // trigger name or ALL
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDisableTriggerClause);
  }

  /// [Dispatch handler] `COMPILE` clause for Oracle ALTER FUNCTION/PROCEDURE/TRIGGER
  pub(crate) fn parse_alter_compile<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCompile));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // COMPILE
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterCompileClause);
  }

  /// [Dispatch handler] `ENABLE [NOVALIDATE]` clause for Oracle ALTER TRIGGER
  pub(crate) fn parse_alter_enable<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordEnable));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ENABLE
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNovalidate);
    self.builder.finish_node(OreqlSyntaxKind::AlterEnableClause);
  }

  /// [Dispatch handler] `DISABLE` clause for Oracle ALTER TRIGGER
  pub(crate) fn parse_alter_disable<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDisable));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DISABLE
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDisableClause);
  }

  /// [Dispatch handler] `ENABLE KEYS` clause (MySQL)
  pub(crate) fn parse_alter_enable_keys<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordEnable));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ENABLE
    self.eat_next_significant_token::<D>(); // KEYS
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterEnableKeysClause);
  }

  /// [Dispatch handler] `DISABLE KEYS` clause (MySQL)
  pub(crate) fn parse_alter_disable_keys<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDisable));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DISABLE
    self.eat_next_significant_token::<D>(); // KEYS
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDisableKeysClause);
  }

  /// Consume bad tokens within an `ALTER TABLE` action until `,` or the next action keyword without emitting a duplicate diagnostic
  fn consume_alter_action_error<D: DialectParser>(&mut self) {
    self.consume_error_tokens_until::<D>(|kind| {
      matches!(
        kind,
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::KeywordAdd
          | OreqlSyntaxKind::KeywordDrop
          | OreqlSyntaxKind::KeywordAlter
          | OreqlSyntaxKind::KeywordRename
          | OreqlSyntaxKind::KeywordSet
      )
    });
  }

  /// Synchronize past unexpected tokens to the next ALTER TABLE action separator/keyword or statement end
  fn synchronize_alter_to_next_action<D: DialectParser>(&mut self) {
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Comma
        | OreqlSyntaxKind::KeywordAdd
        | OreqlSyntaxKind::KeywordDrop
        | OreqlSyntaxKind::KeywordAlter
        | OreqlSyntaxKind::KeywordRename
        | OreqlSyntaxKind::KeywordSet
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      return;
    }
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |kind| {
        matches!(
          kind,
          OreqlSyntaxKind::Comma
            | OreqlSyntaxKind::KeywordAdd
            | OreqlSyntaxKind::KeywordDrop
            | OreqlSyntaxKind::KeywordAlter
            | OreqlSyntaxKind::KeywordRename
            | OreqlSyntaxKind::KeywordSet
        )
      },
    );
  }

  /// [Dispatch handler] `RENAME CONSTRAINT old TO new`: supported by Postgres, Oracle, and others
  pub(crate) fn parse_alter_table_rename_constraint<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRename));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // RENAME
    self.eat_if::<D>(OreqlSyntaxKind::KeywordConstraint);
    D::parse_identifier(self); // old name
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTo);
    D::parse_identifier(self); // new name
    self
      .builder
      .finish_node(OreqlSyntaxKind::RenameConstraintClause);
  }

  /// [Dispatch handler] `VALIDATE CONSTRAINT name`: supported by Postgres, Oracle, and others
  pub(crate) fn parse_alter_table_validate_constraint<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordValidate));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // VALIDATE
    self.eat_if::<D>(OreqlSyntaxKind::KeywordConstraint);
    D::parse_identifier(self); // constraint name
    self
      .builder
      .finish_node(OreqlSyntaxKind::ValidateConstraintClause);
  }

  /// [Dispatch handler] `RESET (param_list)`: resets storage parameters to defaults
  pub(crate) fn parse_alter_table_reset<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReset));
    self.eat_next_significant_token::<D>(); // RESET
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.eat_next_significant_token::<D>(); // (
      loop {
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
          || self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
        {
          break;
        }
        D::parse_identifier(self);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
  }
}
