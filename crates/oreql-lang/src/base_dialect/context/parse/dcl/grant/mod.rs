//! Backbone parsing methods for `GRANT` and `REVOKE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `GRANT [1] privileges [ON [2]] TO grantees [3]`
  ///
  /// - [1] prefix modifiers before privileges
  /// - [2] target object kind and reference via dispatch table
  /// - [3] post-grantee properties, e.g `WITH GRANT OPTION`
  pub fn parse_grant<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `GRANT` keyword and optional prefix modifiers
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordGrant));
    self.eat_next_significant_token::<D>();
    D::parse_grant_prefix_modifier(self);

    // Parse privilege or role list before `ON` or `TO`
    self.parse_privilege_or_role_list::<D>();

    // Parse optional `ON` target via dispatch table
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // ON
      D::parse_grant_target(self);
      self.builder.finish_node(OreqlSyntaxKind::GrantTargetClause);
    }

    // Expect `TO` and parse comma-separated grantees
    if self.expect::<D>(
      OreqlSyntaxKind::KeywordTo,
      OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
    ) {
      self.parse_grant_grantees::<D>();
    }

    // Parse post-grantee properties via dispatch table
    D::parse_grant_post_grantee(self);

    self.builder.finish_node(OreqlSyntaxKind::GrantStatement);
  }

  /// [Backbone] Parse `REVOKE [1] privileges [ON [2]] FROM grantees [3]`
  ///
  /// - [1] prefix modifiers before privileges, e.g `GRANT OPTION FOR`
  /// - [2] target object kind and reference via dispatch table
  /// - [3] post-grantee properties, e.g `CASCADE`, `RESTRICT`
  pub fn parse_revoke<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `REVOKE` keyword and optional prefix modifiers
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRevoke));
    self.eat_next_significant_token::<D>();
    D::parse_revoke_prefix_modifier(self);

    // Parse privilege or role list before `ON` or `FROM`
    self.parse_privilege_or_role_list::<D>();

    // Parse optional `ON` target via dispatch table
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // ON
      D::parse_grant_target(self);
      self.builder.finish_node(OreqlSyntaxKind::GrantTargetClause);
    }

    // Expect `FROM` and parse comma-separated grantees
    if self.expect::<D>(
      OreqlSyntaxKind::KeywordFrom,
      OreqlDiagnosticKind::ExpectedToken { expected: "FROM" },
    ) {
      self.parse_grant_grantees::<D>();
    }

    // Parse post-grantee properties via dispatch table
    D::parse_revoke_post_grantee(self);

    self.builder.finish_node(OreqlSyntaxKind::RevokeStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers after `GRANT`
  pub fn parse_grant_prefix_modifier<D: DialectParser>(&mut self, modifiers: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse prefix modifiers after `REVOKE`, e.g `GRANT OPTION FOR`
  pub fn parse_revoke_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse `ON` target for `GRANT`/`REVOKE` using dispatch table
  pub fn parse_grant_target<D: DialectParser>(&mut self, target_kinds: &SyntaxDispatchTable) {
    if let Some((entry, matched_count)) = target_kinds.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
        D::parse_name_reference(self);
      }
    } else {
      D::parse_name_reference(self);
    }
  }

  /// [Backbone] Parse post-grantee properties for GRANT, e.g `WITH GRANT OPTION`
  pub fn parse_grant_post_grantee<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Backbone] Parse post-grantee properties for REVOKE, e.g `CASCADE`, `RESTRICT`
  pub fn parse_revoke_post_grantee<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(properties);
  }

  /* Dispatch handlers for GRANT/REVOKE targets */

  /// [Dispatch handler] Parse `WITH GRANT OPTION` clause at end of GRANT
  pub(crate) fn parse_with_grant_option_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // WITH
    self.eat_next_significant_token::<D>(); // GRANT
    self.eat_next_significant_token::<D>(); // OPTION
    self
      .builder
      .finish_node(OreqlSyntaxKind::WithGrantOptionClause);
  }

  /// [Dispatch handler] Parse `GRANT OPTION FOR` prefix on REVOKE
  pub(crate) fn parse_grant_option_for_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordGrant));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // GRANT
    self.eat_next_significant_token::<D>(); // OPTION
    self.eat_next_significant_token::<D>(); // FOR
    self
      .builder
      .finish_node(OreqlSyntaxKind::GrantOptionForClause);
  }

  /// [Dispatch handler] Parse `<keyword> <database_ref>` target
  pub(crate) fn parse_grant_database_target<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDatabase));
    self.eat_next_significant_token::<D>(); // DATABASE
    D::parse_name_reference(self);
  }

  /// [Dispatch handler] Parse `<keyword> <schema_ref>` target
  pub(crate) fn parse_grant_schema_target<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSchema));
    self.eat_next_significant_token::<D>(); // SCHEMA
    D::parse_name_reference(self);
  }

  /// [Dispatch handler] Parse `<keyword> <function_ref> [(args)]` target
  pub(crate) fn parse_grant_function_target<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordFunction | OreqlSyntaxKind::KeywordProcedure
    ));
    self.eat_next_significant_token::<D>(); // FUNCTION | PROCEDURE
    D::parse_name_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_expression_list::<D>();
    }
  }

  /// [Dispatch handler] Parse `<keyword> <type_ref>` target
  pub(crate) fn parse_grant_type_target<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordType));
    self.eat_next_significant_token::<D>(); // TYPE
    D::parse_name_reference(self);
  }

  /* Private helpers */

  /// Parse comma-separated privilege/role entries until `ON`, `TO`, `FROM`, or statement end
  pub(crate) fn parse_privilege_or_role_list<D: DialectParser>(&mut self) {
    self.builder.start_node();
    let mut parsed_any = false;
    loop {
      let kind = self.next_significant_kind::<D>();
      if matches!(
        kind,
        OreqlSyntaxKind::KeywordOn
          | OreqlSyntaxKind::KeywordTo
          | OreqlSyntaxKind::KeywordFrom
          | OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        break;
      }
      // Parse one Privilege entry
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // keyword or identifier
      // `ALL PRIVILEGES` is a compound privilege: consume PRIVILEGES after ALL
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPrivileges) {
        self.eat_next_significant_token::<D>();
      }
      // Optional column list on a privilege, e.g `SELECT (a, b)`
      if self.next_significant_kind::<D>() == OreqlSyntaxKind::LParen {
        self.parse_parenthesized_identifier_list::<D>();
      }
      self.builder.finish_node(OreqlSyntaxKind::Privilege);
      parsed_any = true;
      // Comma between privileges sits flat in PrivilegeList, outside Privilege
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    if !parsed_any {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "privilege or role",
        },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }
    self.builder.finish_node(OreqlSyntaxKind::PrivilegeList);
  }

  /// Parse comma-separated grantees: `[USER] ident | 'user'@'host' [, ...]`
  pub(crate) fn parse_grant_grantees<D: DialectParser>(&mut self) {
    self.builder.start_node();
    loop {
      // Parse one Grantee entry
      self.builder.start_node();
      self.eat_if::<D>(OreqlSyntaxKind::KeywordUser);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::String) {
        self.eat_next_significant_token::<D>();
      } else {
        D::parse_identifier(self);
      }
      // Optional MySQL `@'host'` or `@host` suffix
      if self.eat_if::<D>(OreqlSyntaxKind::At) {
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::String) {
          self.eat_next_significant_token::<D>();
        } else {
          D::parse_identifier(self);
        }
      }
      // Dialect-specific suffix after grantee name, e.g Redshift `NAMESPACE 'ns_id'`
      D::parse_grant_grantee_suffix(self);
      self.builder.finish_node(OreqlSyntaxKind::Grantee);
      // Comma between grantees sits flat in GranteeList, outside Grantee
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::GranteeList);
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
  fn grant_all_on_table__should_parse() {
    assert_tree!(
      "GRANT ALL ON t TO admin",
      r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordAll "ALL")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "admin"))))"#
    );
  }

  #[test]
  fn grant_role_to_multiple_users__should_parse() {
    assert_tree!(
      "GRANT analyst TO alice, bob",
      r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "analyst")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))
    (Comma ",")
    (Grantee
      (Whitespace " ")
      (Identifier "bob"))))"#
    );
  }

  #[test]
  fn revoke_select_on_table__should_parse() {
    assert_tree!(
      "REVOKE SELECT ON TABLE t FROM guest CASCADE",
      r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "guest")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
    );
  }

  #[test]
  fn grant_column_privileges_with_grant_option__should_parse() {
    assert_tree!(
      "GRANT SELECT (a, b) ON TABLE t TO 'alice'@'localhost' WITH GRANT OPTION",
      r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (String "'alice'")
      (At "@")
      (String "'localhost'")))
  (WithGrantOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
    );
  }

  #[test]
  fn revoke_grant_option_for_schema_cascade__should_parse() {
    assert_tree!(
      "REVOKE GRANT OPTION FOR SELECT ON SCHEMA s FROM user1 CASCADE",
      r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (GrantOptionForClause
    (Whitespace " ")
    (KeywordGrant "GRANT")
    (Whitespace " ")
    (KeywordOption "OPTION")
    (Whitespace " ")
    (KeywordFor "FOR"))
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "s"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
    );
  }

  #[test]
  fn grant_missing_to__should_emit_diagnostic() {
    let pool = OreqlStringPool::new("GRANT SELECT ON t");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .map(|diag| &diag.kind)
        .collect::<Vec<_>>(),
      vec![&OreqlDiagnosticKind::ExpectedToken { expected: "TO" }]
    );
  }

  #[test]
  fn grant_empty_privileges__should_emit_diagnostic() {
    let pool = OreqlStringPool::new("GRANT TO u");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .map(|diag| &diag.kind)
        .collect::<Vec<_>>(),
      vec![&OreqlDiagnosticKind::ExpectedOneOf {
        expected: "privilege or role",
      }]
    );
  }
}
