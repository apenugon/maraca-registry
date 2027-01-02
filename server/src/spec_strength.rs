//! Static contract-strength & spec-compliance grader for Rattle/AnTT crates.
//!
//! Distinguishes true value-level mathematical spec compliance (`FullSpec`)
//! from shape/length/empty-guard-only contracts (`BoundsOnly`), vacuous
//! contracts (`Vacuous`), and unannotated functions (`None`).
//!
//! Shared semantics with `maraca-registry/server` so local `maraca shake` /
//! `maraca audit` grades match `maraca.dev` 1-for-1.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Per-function contract strength grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractStrength {
    /// No `requires` / `ensures` contract (memory safety / totality only).
    None,
    /// Contains a vacuous `ensures` clause (`⊤`, `true`, `True`, `()`, `... → ⊤`).
    Vacuous,
    /// Has non-vacuous contracts, but only proves shapes, lengths, numeric
    /// ranges, empty-input guards, or one-sided `elim ... | Err _ ↦ ⊤`.
    BoundsOnly,
    /// Value-level behavioral specification: binds `result` / `self.new` via
    /// exact equality, biconditional, or two-sided `elim` against substantive
    /// expressions or computational `specs/*.antt` definitions.
    FullSpec,
}

impl ContractStrength {
    pub fn as_str(self) -> &'static str {
        match self {
            ContractStrength::None => "none",
            ContractStrength::Vacuous => "vacuous",
            ContractStrength::BoundsOnly => "bounds_only",
            ContractStrength::FullSpec => "full_spec",
        }
    }
}

/// Strength report for one `pub fn`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FnContractReport {
    pub file: String,
    pub name: String,
    pub strength: ContractStrength,
    pub reason: String,
    pub ensures_count: usize,
    pub requires_count: usize,
}

/// A standalone mathematical theorem proved in AnTT (`proofs/*.antt` / `specs/*.antt`),
/// distinct from compiler-generated verification-condition obligations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvedTheorem {
    pub file: String,
    pub name: String,
    pub category: String,
    pub statement: String,
}

/// A semantic contract-review warning (crediting Krshs90/rattle-guard & dhruvildarji/rattle-audit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewWarning {
    pub rule_id: String,
    pub file: String,
    pub fn_name: String,
    pub message: String,
    pub credit: String,
}

/// Aggregate contract-strength report for a crate.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CrateSpecReport {
    pub pub_fn_count: usize,
    pub full_spec_count: usize,
    pub bounds_only_count: usize,
    pub vacuous_count: usize,
    pub unannotated_count: usize,
    pub proof_tier: String,
    pub proof_tier_label: String,
    pub functions: Vec<FnContractReport>,
    #[serde(default)]
    pub proved_theorems: Vec<ProvedTheorem>,
    #[serde(default)]
    pub review_warnings: Vec<ReviewWarning>,
}

/// Extract standalone proved mathematical theorems from `.antt` proof/spec files
/// (excluding compiler-generated VC obligations like `*-goal`, `*-overflow_*`, etc.).
pub fn extract_standalone_theorems(files: &[(String, String)]) -> Vec<ProvedTheorem> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for (file_path, text) in files {
        let lines: Vec<&str> = text.lines().collect();
        for (i, raw_line) in lines.iter().enumerate() {
            let trimmed = raw_line.trim();
            if trimmed.starts_with("--")
                || trimmed.starts_with("from ")
                || trimmed.starts_with("pub from ")
                || trimmed.starts_with("abbrev ")
                || trimmed.starts_with("unfoldable ")
                || trimmed.starts_with("data ")
                || trimmed.starts_with("record ")
            {
                continue;
            }
            let Some(rest) = trimmed.strip_prefix("pub ") else {
                continue;
            };
            let Some((raw_name, raw_ty)) = rest.split_once(':') else {
                continue;
            };
            let name = raw_name.trim();
            if name.is_empty()
                || name.contains(' ')
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '\''))
            {
                continue;
            }
            if is_compiler_obligation_name(name) {
                continue;
            }
            // Gather multi-line type signature up to the defining equation `name ... =`.
            let mut stmt = raw_ty.trim().to_string();
            let mut j = i + 1;
            while j < lines.len() && j <= i + 6 {
                let lt = lines[j].trim();
                if lt.is_empty()
                    || lt.starts_with("--")
                    || lt.starts_with("unfolding ")
                    || lt.starts_with("pub ")
                    || lt.starts_with("abbrev ")
                    || lt.starts_with("unfoldable ")
                    || lt.starts_with(&format!("{name} "))
                    || lt.starts_with(&format!("{name}="))
                {
                    break;
                }
                if !stmt.is_empty() {
                    stmt.push(' ');
                }
                stmt.push_str(lt);
                j += 1;
            }
            let stmt_norm = normalize_ws(&stmt);
            // Must express a universally quantified proposition/theorem (not a compiler VC
            // obligation alias `*-goal` and not a nullary ground constant check like
            // `length ret_spec ≡ 1` which belongs in `#[test]`).
            let has_quantifier = stmt_norm.contains('∀')
                || ((stmt_norm.contains("→") || stmt_norm.contains("->"))
                    && (stmt_norm.contains('(') || stmt_norm.contains('{'))
                    && stmt_norm.contains(':'));
            if stmt_norm.contains("-goal")
                || !has_quantifier
                || !(stmt_norm.contains('≡')
                    || stmt_norm.contains("→")
                    || stmt_norm.contains("->")
                    || stmt_norm.contains('∀')
                    || stmt_norm.contains('≤')
                    || stmt_norm.contains('<')
                    || stmt_norm.contains('≢')
                    || stmt_norm.contains('×'))
            {
                continue;
            }
            // Reject trivial definitional `= refl` tautologies (e.g. `foo x = [0xC3]` proved by `refl`).
            let mut body_lines = Vec::new();
            let mut k = j;
            while k < lines.len() && k <= j + 4 {
                let bt = lines[k].trim();
                if bt.is_empty()
                    || bt.starts_with("--")
                    || bt.starts_with("pub ")
                    || bt.starts_with("abbrev ")
                    || bt.starts_with("unfoldable ")
                {
                    break;
                }
                body_lines.push(bt);
                k += 1;
            }
            let body_joined = normalize_ws(&body_lines.join(" "));
            if let Some((_, rhs)) = body_joined.split_once('=') {
                let rhs_trim = rhs.trim();
                if rhs_trim == "refl" || rhs_trim.starts_with("refl ") || rhs_trim == "(refl)" {
                    continue;
                }
            }
            let key = format!("{file_path}:{name}");
            if !seen.insert(key) {
                continue;
            }
            let category = classify_theorem_category(name, &stmt_norm);
            out.push(ProvedTheorem {
                file: file_path.clone(),
                name: name.to_string(),
                category: category.to_string(),
                statement: stmt_norm.chars().take(240).collect(),
            });
        }
    }
    out
}

fn is_compiler_obligation_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower == "default_tactic" {
        return true;
    }
    let obligation_markers = [
        "-goal",
        "-overflow",
        "-underflow",
        "-bounds",
        "-index",
        "-returns",
        "-clause",
        "-invariant",
        "-init",
        "-preserved",
        "-terminates",
        "-unreachable",
        "-div_zero",
        "-rem_zero",
        "-shift",
        "-cast",
        "-pre",
        "-post",
        "-assert",
        "-panic",
        "-match",
    ];
    obligation_markers.iter().any(|m| lower.contains(m))
}

fn classify_theorem_category(name: &str, stmt: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    let s = stmt.to_ascii_lowercase();
    if n.contains("roundtrip")
        || n.contains("round_trip")
        || n.contains("inverse")
        || n.contains("invert")
        || (n.contains("decode") && n.contains("encode"))
        || (n.contains("decompress") && n.contains("compress"))
        || (n.contains("unfilter") && n.contains("filter"))
        || (n.contains("parse") && (n.contains("format") || n.contains("serialize")))
        || (s.contains("decode") && s.contains("encode"))
        || (s.contains("decompress") && s.contains("compress"))
    {
        "round_trip"
    } else if n.contains("sound")
        || n.contains("correct")
        || n.contains("valid")
        || n.contains("injective")
        || n.contains("deterministic")
        || n.contains("safety")
        || n.contains("preserve")
        || n.contains("refin")
    {
        "soundness"
    } else if n.contains("complete")
        || n.contains("accept")
        || n.contains("total")
        || n.contains("canonical")
    {
        "completeness"
    } else if n.contains("assoc")
        || n.contains("comm")
        || n.contains("idemp")
        || n.contains("monoton")
        || n.contains("trans")
        || n.contains("sym")
        || n.contains("refl")
    {
        "algebraic"
    } else {
        "lemma"
    }
}

/// Analyze `specs/*.antt` files and return the set of spec identifiers whose
/// definitions are pure shape/length/range predicates (e.g. `Digest32 n = n ≡ 32`,
/// `ProgBound n = (1 ≤ n) × (n ≤ 1024)`), rather than value-level computations.
pub fn collect_shape_only_specs(spec_texts: &[String]) -> BTreeSet<String> {
    let mut defs: BTreeMap<String, String> = BTreeMap::new();
    for text in spec_texts {
        parse_antt_spec_defs(text, &mut defs);
    }

    let mut shape_only: BTreeSet<String> = BTreeSet::new();
    for (name, body) in &defs {
        if is_shape_only_spec_body(body) {
            shape_only.insert(name.clone());
        }
    }
    shape_only
}

fn parse_antt_spec_defs(text: &str, out: &mut BTreeMap<String, String>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        let after_kw = trimmed
            .strip_prefix("abbrev pub ")
            .or_else(|| trimmed.strip_prefix("unfoldable pub "))
            .or_else(|| trimmed.strip_prefix("pub "));
        if let Some(rest) = after_kw {
            if let Some(name) = rest.split(|c: char| c.is_whitespace() || c == ':').next() {
                if !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                    && rest.contains(':')
                {
                    // Collect subsequent equation lines for `name` until blank line or next declaration.
                    let mut body = String::new();
                    let mut j = i + 1;
                    while j < lines.len() {
                        let l = lines[j];
                        let lt = l.trim();
                        if lt.is_empty()
                            || lt.starts_with("--")
                            || lt.starts_with("abbrev ")
                            || lt.starts_with("unfoldable ")
                            || lt.starts_with("pub ")
                            || lt.starts_with("from ")
                            || lt.starts_with("mod ")
                        {
                            break;
                        }
                        if !body.is_empty() {
                            body.push(' ');
                        }
                        if let Some((_, rhs)) = lt.split_once('=') {
                            body.push_str(rhs.trim());
                        } else {
                            body.push_str(lt);
                        }
                        j += 1;
                    }
                    if !body.is_empty() {
                        out.insert(name.to_string(), body);
                    }
                }
            }
        }
        i += 1;
    }
}

fn is_shape_only_spec_body(body: &str) -> bool {
    let b = body.trim();
    if b.is_empty() {
        return true;
    }
    // Computational / value-level operators indicate a real mathematical spec.
    let value_ops = [
        "cond ",
        "elim ",
        "get_elem?",
        "get_or",
        "bit_xor",
        "bit_and",
        "bit_or",
        "rotate_right",
        "rotate_left",
        "∷",
        "++",
        " + ",
        " - ",
        " * ",
        " / ",
        " % ",
        "eqb ",
        "ltb ",
        "leb ",
        "some ",
        "none",
        "Some ",
        "None",
        "true",
        "false",
    ];
    if value_ops.iter().any(|op| b.contains(op)) {
        return false;
    }
    // If body is strictly simple comparisons/conjunctions over lengths/bounds
    // (e.g. `n ≡ 32`, `(1 ≤ n) × (n ≤ 1024)`, `(s ≤ e) × (e ≤ tlen)`), it's shape-only.
    true
}

/// Extract balanced `{ ... }` blocks following `keyword` (`ensures` or `requires`),
/// allowing an optional clause label (e.g. `ensures value { ... }` or `requires bounds-end { ... }`).
pub fn extract_contract_clauses(decl: &str, keyword: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = decl.as_bytes();
    let kw = keyword.as_bytes();
    let mut i = 0;
    while i + kw.len() <= bytes.len() {
        if &bytes[i..i + kw.len()] == kw {
            let prev_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let after_kw = i + kw.len();
            let next_ok = after_kw < bytes.len()
                && (bytes[after_kw].is_ascii_whitespace() || bytes[after_kw] == b'{');
            if prev_ok && next_ok {
                let mut j = after_kw;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && (bytes[j].is_ascii_alphabetic() || bytes[j] == b'_') {
                    let mut label_end = j + 1;
                    while label_end < bytes.len()
                        && (bytes[label_end].is_ascii_alphanumeric()
                            || bytes[label_end] == b'_'
                            || bytes[label_end] == b'-')
                    {
                        label_end += 1;
                    }
                    let mut after_label = label_end;
                    while after_label < bytes.len() && bytes[after_label].is_ascii_whitespace() {
                        after_label += 1;
                    }
                    if after_label < bytes.len() && bytes[after_label] == b'{' {
                        j = after_label;
                    }
                }
                if j < bytes.len() && bytes[j] == b'{' {
                    let start = j + 1;
                    let mut depth = 1usize;
                    j += 1;
                    while j < bytes.len() && depth > 0 {
                        if bytes[j] == b'{' {
                            depth += 1;
                        } else if bytes[j] == b'}' {
                            depth -= 1;
                        }
                        j += 1;
                    }
                    if depth == 0 {
                        let body = decl[start..j - 1].trim().to_string();
                        out.push(body);
                        i = j;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out
}

/// Check if a single `ensures` clause body is trivially vacuous (`⊤`, `true`, `... → ⊤`).
pub fn is_vacuous_clause(clause: &str) -> bool {
    let t = clause.trim();
    if t.is_empty() || matches!(t, "⊤" | "true" | "True" | "()" | "Top") {
        return true;
    }
    // Check `P → ⊤` or `P -> ⊤`
    for arrow in ["→", "->"] {
        if let Some((_, rhs)) = t.rsplit_once(arrow) {
            let r = rhs.trim().trim_end_matches(')').trim();
            if matches!(r, "⊤" | "true" | "True" | "()") {
                return true;
            }
        }
    }
    false
}

/// Detect trivially unsatisfiable / vacuous `requires` preconditions
/// (which allow proving ANY arbitrary `ensures` postcondition by ex falso!).
pub fn detect_vacuous_precondition(requires: &[String]) -> Option<String> {
    let mut eq_const: BTreeMap<String, i128> = BTreeMap::new();
    let mut lower_gt: BTreeMap<String, i128> = BTreeMap::new(); // var > c
    let mut lower_ge: BTreeMap<String, i128> = BTreeMap::new(); // var >= c
    let mut upper_lt: BTreeMap<String, i128> = BTreeMap::new(); // var < c
    let mut upper_le: BTreeMap<String, i128> = BTreeMap::new(); // var <= c
    let mut positive_atoms: BTreeSet<String> = BTreeSet::new();
    let mut negated_atoms: BTreeSet<String> = BTreeSet::new();

    for raw in requires {
        let norm = normalize_ws(raw);
        let t = norm.trim().trim_matches(|c| c == '(' || c == ')').trim();
        if matches!(t, "⊥" | "false" | "False" | "Void" | "Empty" | "Bot") {
            return Some(format!("unsatisfiable precondition `{t}`"));
        }
        // Check each conjunct split by `×`, `∧`, `&&`
        let parts: Vec<&str> = t
            .split(|c| c == '×' || c == '∧')
            .flat_map(|s| s.split("&&"))
            .map(|s| s.trim().trim_matches(|c| c == '(' || c == ')').trim())
            .filter(|s| !s.is_empty())
            .collect();

        for part in parts {
            if matches!(part, "⊥" | "false" | "False" | "Void" | "Empty" | "Bot") {
                return Some(format!("unsatisfiable conjunct `{part}` in requires"));
            }
            // Track direct negation contradictions: `P` and `¬P` / `!P`
            if let Some(inner) = part
                .strip_prefix('¬')
                .or_else(|| part.strip_prefix('!'))
                .or_else(|| part.strip_prefix("not "))
            {
                let atom = inner.trim().trim_matches(|c| c == '(' || c == ')').trim().to_string();
                if positive_atoms.contains(&atom) {
                    return Some(format!("contradictory requires: `{atom}` and `¬{atom}`"));
                }
                negated_atoms.insert(atom);
            } else {
                if negated_atoms.contains(part) {
                    return Some(format!("contradictory requires: `{part}` and `¬{part}`"));
                }
                positive_atoms.insert(part.to_string());
            }

            // Check binary comparisons: `lhs OP rhs`
            for (op, kind) in [
                (" ≡ ", "eq"),
                (" == ", "eq"),
                (" ≢ ", "ne"),
                (" != ", "ne"),
                (" ≤ ", "le"),
                (" <= ", "le"),
                (" ≥ ", "ge"),
                (" >= ", "ge"),
                (" < ", "lt"),
                (" > ", "gt"),
            ] {
                if let Some((lhs_raw, rhs_raw)) = part.split_once(op) {
                    let lhs = lhs_raw.trim();
                    let rhs = rhs_raw.trim();
                    if lhs == rhs && matches!(kind, "ne" | "lt" | "gt") {
                        return Some(format!("irreflexive contradiction `{part}` in requires"));
                    }
                    if let (Ok(a), Ok(b)) = (lhs.parse::<i128>(), rhs.parse::<i128>()) {
                        let sat = match kind {
                            "eq" => a == b,
                            "ne" => a != b,
                            "lt" => a < b,
                            "le" => a <= b,
                            "gt" => a > b,
                            "ge" => a >= b,
                            _ => true,
                        };
                        if !sat {
                            return Some(format!("always-false numeric requires `{part}`"));
                        }
                    } else if (lhs == "true" && rhs == "false") || (lhs == "false" && rhs == "true")
                    {
                        if kind == "eq" {
                            return Some(format!("always-false boolean requires `{part}`"));
                        }
                    } else if let Ok(c) = rhs.parse::<i128>() {
                        let var = lhs.to_string();
                        match kind {
                            "eq" => {
                                if let Some(&prev) = eq_const.get(&var) {
                                    if prev != c {
                                        return Some(format!(
                                            "contradictory requires: `{var} == {prev}` and `{var} == {c}`"
                                        ));
                                    }
                                }
                                eq_const.insert(var.clone(), c);
                            }
                            "gt" => {
                                lower_gt
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).max(c))
                                    .or_insert(c);
                            }
                            "ge" => {
                                lower_ge
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).max(c))
                                    .or_insert(c);
                            }
                            "lt" => {
                                upper_lt
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).min(c))
                                    .or_insert(c);
                            }
                            "le" => {
                                upper_le
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).min(c))
                                    .or_insert(c);
                            }
                            _ => {}
                        }
                    } else if let Ok(c) = lhs.parse::<i128>() {
                        // Flip `c OP var` into `var FLIPPED_OP c`
                        let var = rhs.to_string();
                        match kind {
                            "eq" => {
                                if let Some(&prev) = eq_const.get(&var) {
                                    if prev != c {
                                        return Some(format!(
                                            "contradictory requires: `{var} == {prev}` and `{var} == {c}`"
                                        ));
                                    }
                                }
                                eq_const.insert(var.clone(), c);
                            }
                            "lt" => {
                                // c < var => var > c
                                lower_gt
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).max(c))
                                    .or_insert(c);
                            }
                            "le" => {
                                // c <= var => var >= c
                                lower_ge
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).max(c))
                                    .or_insert(c);
                            }
                            "gt" => {
                                // c > var => var < c
                                upper_lt
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).min(c))
                                    .or_insert(c);
                            }
                            "ge" => {
                                // c >= var => var <= c
                                upper_le
                                    .entry(var.clone())
                                    .and_modify(|v| *v = (*v).min(c))
                                    .or_insert(c);
                            }
                            _ => {}
                        }
                    }
                    break;
                }
            }
        }
    }

    // Check cross-bound contradictions per variable
    let all_vars: BTreeSet<String> = eq_const
        .keys()
        .chain(lower_gt.keys())
        .chain(lower_ge.keys())
        .chain(upper_lt.keys())
        .chain(upper_le.keys())
        .cloned()
        .collect();
    for var in all_vars {
        // Effective integer lower bound (var >= lo) and upper bound (var <= hi)
        let lo = match (lower_gt.get(&var), lower_ge.get(&var)) {
            (Some(&g), Some(&ge)) => Some((g.saturating_add(1)).max(ge)),
            (Some(&g), None) => Some(g.saturating_add(1)),
            (None, Some(&ge)) => Some(ge),
            (None, None) => None,
        };
        let hi = match (upper_lt.get(&var), upper_le.get(&var)) {
            (Some(&l), Some(&le)) => Some((l.saturating_sub(1)).min(le)),
            (Some(&l), None) => Some(l.saturating_sub(1)),
            (None, Some(&le)) => Some(le),
            (None, None) => None,
        };
        if let (Some(l), Some(h)) = (lo, hi) {
            if l > h {
                return Some(format!(
                    "contradictory integer bounds on `{var}` in requires (requires {var} >= {l} and {var} <= {h})"
                ));
            }
        }
        if let Some(&eq) = eq_const.get(&var) {
            if let Some(l) = lo {
                if eq < l {
                    return Some(format!(
                        "contradictory requires: `{var} == {eq}` violates `{var} >= {l}`"
                    ));
                }
            }
            if let Some(h) = hi {
                if eq > h {
                    return Some(format!(
                        "contradictory requires: `{var} == {eq}` violates `{var} <= {h}`"
                    ));
                }
            }
        }
    }

    None
}

/// Check if an `ensures` clause is a pure type-redundant bound on an unsigned primitive return type
/// (RG016, credited to Krshs90/rattle-guard).
pub fn is_type_redundant_unsigned_bound(clause: &str, ret_type: &str) -> bool {
    let rt = ret_type.trim();
    let max_val: u128 = match rt {
        "u8" => u8::MAX as u128,
        "u16" => u16::MAX as u128,
        "u32" => u32::MAX as u128,
        "u64" => u64::MAX as u128,
        "u128" => u128::MAX,
        "usize" => u64::MAX as u128,
        _ => return false,
    };
    let norm = normalize_ws(clause);
    let parts: Vec<&str> = norm
        .split(|c| c == '×' || c == '∧')
        .flat_map(|s| s.split("&&"))
        .map(|s| s.trim().trim_matches(|c| c == '(' || c == ')').trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return false;
    }
    parts.iter().all(|part| {
        for (op, kind) in [
            (" ≤ ", "le"),
            (" <= ", "le"),
            (" ≥ ", "ge"),
            (" >= ", "ge"),
            (" < ", "lt"),
            (" > ", "gt"),
        ] {
            if let Some((lhs_raw, rhs_raw)) = part.split_once(op) {
                let lhs = lhs_raw.trim();
                let rhs = rhs_raw.trim();
                if lhs == "result" {
                    if let Ok(c) = rhs.parse::<u128>() {
                        return match kind {
                            "ge" => c == 0,
                            "le" => c >= max_val,
                            "lt" => max_val < u128::MAX && c >= max_val + 1,
                            _ => false,
                        };
                    }
                } else if rhs == "result" {
                    if let Ok(c) = lhs.parse::<u128>() {
                        return match kind {
                            "le" => c == 0,
                            "ge" => c >= max_val,
                            "gt" => max_val < u128::MAX && c >= max_val + 1,
                            _ => false,
                        };
                    }
                }
            }
        }
        false
    })
}

/// Grade a single `pub fn` declaration (including its `requires`/`ensures`/`panics_only_if` clauses).
pub fn grade_pub_fn_decl(
    file: &str,
    fn_name: &str,
    decl: &str,
    shape_only_specs: &BTreeSet<String>,
) -> FnContractReport {
    let ensures = extract_contract_clauses(decl, "ensures");
    let requires = extract_contract_clauses(decl, "requires");
    let panics_only_if = extract_contract_clauses(decl, "panics_only_if");
    let ret_type = extract_return_type(decl);

    // RG013 (Krshs90/rattle-guard): vacuous `panics_only_if { true }` / `⊤`.
    for p in &panics_only_if {
        if is_vacuous_clause(p) {
            return FnContractReport {
                file: file.to_string(),
                name: fn_name.to_string(),
                strength: ContractStrength::Vacuous,
                reason: "vacuous panics_only_if clause (`⊤` / `true`) [RG013]".to_string(),
                ensures_count: ensures.len(),
                requires_count: requires.len(),
            };
        }
    }

    if let Some(vac_reason) = detect_vacuous_precondition(&requires) {
        return FnContractReport {
            file: file.to_string(),
            name: fn_name.to_string(),
            strength: ContractStrength::Vacuous,
            reason: vac_reason,
            ensures_count: ensures.len(),
            requires_count: requires.len(),
        };
    }

    if ensures.is_empty() {
        if requires.is_empty() {
            return FnContractReport {
                file: file.to_string(),
                name: fn_name.to_string(),
                strength: ContractStrength::None,
                reason: "no functional contract (memory safety / totality only)".to_string(),
                ensures_count: 0,
                requires_count: 0,
            };
        }
        return FnContractReport {
            file: file.to_string(),
            name: fn_name.to_string(),
            strength: ContractStrength::BoundsOnly,
            reason: "precondition only (no ensures postcondition)".to_string(),
            ensures_count: 0,
            requires_count: requires.len(),
        };
    }

    for c in &ensures {
        if is_vacuous_clause(c) {
            return FnContractReport {
                file: file.to_string(),
                name: fn_name.to_string(),
                strength: ContractStrength::Vacuous,
                reason: "vacuous ensures clause (`⊤` / `true`)".to_string(),
                ensures_count: ensures.len(),
                requires_count: requires.len(),
            };
        }
    }

    // RG016 (Krshs90/rattle-guard): pure type-redundant unsigned bounds.
    if ensures
        .iter()
        .all(|c| is_type_redundant_unsigned_bound(c, &ret_type))
    {
        return FnContractReport {
            file: file.to_string(),
            name: fn_name.to_string(),
            strength: ContractStrength::Vacuous,
            reason: format!(
                "type-redundant unsigned bound on `{}` [RG016]",
                ret_type.trim()
            ),
            ensures_count: ensures.len(),
            requires_count: requires.len(),
        };
    }

    // RG014 (Krshs90/rattle-guard) / result-free (dhruvildarji/rattle-audit)
    let has_non_unit_return = !ret_type.trim().is_empty() && ret_type.trim() != "()";
    let result_disconnected =
        has_non_unit_return && !ensures.iter().any(|c| ident_occurs_in(c, "result"));

    // Special case: genuine getter functions (`len`, `capacity`, `count`, `prog_len`,
    // `available`, `is_empty`) where `result ≡ length self.now.<field>` or `result ≡ self.now.<field>`
    // IS the complete functional spec of the getter!
    let is_length_getter = matches!(
        fn_name,
        "len" | "length" | "capacity" | "cap" | "count" | "size" | "prog_len" | "is_empty"
    ) || fn_name.ends_with("_len")
        || fn_name.ends_with("_count")
        || fn_name.ends_with("_size");

    let is_empty_init_or_clear = matches!(
        fn_name,
        "new" | "with_capacity" | "clear" | "reset" | "default" | "init"
    );

    let has_non_unit_payload = return_type_has_non_unit_payload(&ret_type);
    let takes_mut_self = decl.contains("&mut self");

    let mut has_full_spec = false;
    let mut has_true_branch = false;
    let mut has_false_branch = false;
    let mut has_self_value_eq = false;
    let mut weak_reasons: Vec<String> = Vec::new();

    for c in &ensures {
        let norm = normalize_ws(c);

        // Track two-sided boolean biconditionals spread across separate ensures clauses
        // (e.g., `result ≡ true → P` + `result ≡ false → Q`, or `P → result ≡ true` + `result ≡ true → Q`).
        if norm.contains("result ≡ true") || norm.contains("result == true") {
            if norm.contains("→") || norm.contains("->") {
                has_true_branch = true;
            }
        }
        if norm.contains("result ≡ false") || norm.contains("result == false") {
            if norm.contains("→") || norm.contains("->") {
                has_false_branch = true;
            }
        }

        match classify_single_clause(
            &norm,
            is_length_getter,
            is_empty_init_or_clear,
            has_non_unit_payload,
            takes_mut_self,
            shape_only_specs,
        ) {
            ClauseGrade::FullSpec => {
                has_full_spec = true;
            }
            ClauseGrade::SelfFieldExact => {
                has_self_value_eq = true;
            }
            ClauseGrade::Weak(reason) => {
                if !weak_reasons.contains(&reason) {
                    weak_reasons.push(reason);
                }
            }
        }
    }

    // Two-sided boolean biconditional across clauses (e.g. `is_empty`, `ct_eq_32`, `classify`).
    if has_true_branch && has_false_branch {
        // Ensure it's not purely `length x ≡ 0 → result ≡ true` AND `1 ≤ length x → result ≡ false`
        // unless it's an `is_empty`-style function, where that IS the exact spec!
        if is_length_getter || ensures.iter().any(|c| !is_empty_guard_only(&normalize_ws(c))) {
            has_full_spec = true;
        }
    }

    // Check `a ≡ b → result ≡ true` paired with `result ≡ true → BytesEq32 a b` (biconditional equality).
    if ensures.len() >= 2 {
        let forward_eq = ensures
            .iter()
            .any(|c| {
                let n = normalize_ws(c);
                n.contains("→ result ≡ true") && !is_empty_guard_only(&n)
            });
        let reverse_eq = ensures
            .iter()
            .any(|c| {
                let n = normalize_ws(c);
                (n.starts_with("result ≡ true →") || n.starts_with("(result ≡ true) →"))
                    && !is_length_only_expr(n.split('→').nth(1).unwrap_or(""), shape_only_specs)
            });
        if forward_eq && reverse_eq {
            has_full_spec = true;
        }
    }

    if has_self_value_eq && !result_disconnected {
        has_full_spec = true;
    }

    if has_full_spec && !result_disconnected {
        FnContractReport {
            file: file.to_string(),
            name: fn_name.to_string(),
            strength: ContractStrength::FullSpec,
            reason: "value-level behavioral spec verified in AnTT".to_string(),
            ensures_count: ensures.len(),
            requires_count: requires.len(),
        }
    } else {
        if result_disconnected {
            weak_reasons.push(format!(
                "result-free postcondition (returns `{}` without constraining `result`) [RG014]",
                ret_type.trim()
            ));
        }
        let reason = if weak_reasons.is_empty() {
            "bounds/shape-only contract (does not specify full input-output value relation)"
                .to_string()
        } else {
            weak_reasons.join("; ")
        };
        FnContractReport {
            file: file.to_string(),
            name: fn_name.to_string(),
            strength: ContractStrength::BoundsOnly,
            reason,
            ensures_count: ensures.len(),
            requires_count: requires.len(),
        }
    }
}

enum ClauseGrade {
    FullSpec,
    SelfFieldExact,
    Weak(String),
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_return_type(decl: &str) -> String {
    // Take the portion of `decl` before `requires`/`ensures` and after `->`.
    let head = decl
        .split("requires")
        .next()
        .unwrap_or(decl)
        .split("ensures")
        .next()
        .unwrap_or(decl);
    if let Some((_, ret)) = head.split_once("->") {
        ret.split("where").next().unwrap_or(ret).trim().to_string()
    } else {
        String::new()
    }
}

fn return_type_has_non_unit_payload(ret_type: &str) -> bool {
    let t = ret_type.trim();
    if let Some(rest) = t.strip_prefix("Result<") {
        let inner = rest.trim_start();
        return !inner.starts_with("(),") && !inner.starts_with("() ,");
    }
    if let Some(rest) = t.strip_prefix("Option<") {
        let inner = rest.trim_start();
        return !inner.starts_with("()>");
    }
    false
}

/// Extract the balanced `[ ... ]` block immediately following `elim result` (or `elim (result)`),
/// returning its top-level `|`-separated arms without splitting inside nested `[ ... ]`.
fn extract_elim_result_arms(clause: &str) -> Vec<String> {
    let idx = clause
        .find("elim result")
        .or_else(|| clause.find("elim (result"));
    let Some(start_kw) = idx else {
        return vec![];
    };
    let after = &clause[start_kw..];
    let Some(rel_open) = after.find('[') else {
        return vec![];
    };
    let bytes = after.as_bytes();
    let mut depth = 0usize;
    let mut arms = Vec::new();
    let mut cur_start = rel_open + 1;
    let mut i = rel_open;
    while i < bytes.len() {
        match bytes[i] {
            b'[' => {
                depth += 1;
            }
            b']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let seg = after[cur_start..i].trim();
                    if !seg.is_empty() {
                        arms.push(seg.to_string());
                    }
                    break;
                }
            }
            b'|' if depth == 1 => {
                let seg = after[cur_start..i].trim();
                if !seg.is_empty() {
                    arms.push(seg.to_string());
                }
                cur_start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    arms
}

/// Strip trivial reflexive tautologies like `(x.foo ≡ x.foo)` or `x == x` so
/// an agent cannot game payload-binding checks with `v ≡ v`.
fn strip_reflexive_tautologies(expr: &str) -> String {
    let mut kept = Vec::new();
    for part in expr.split(|c| c == '×' || c == '∧') {
        let p = part.trim().trim_matches(|c| c == '(' || c == ')').trim();
        let is_refl = p
            .split_once(" ≡ ")
            .or_else(|| p.split_once(" == "))
            .map(|(l, r)| l.trim() == r.trim())
            .unwrap_or(false);
        if !is_refl {
            kept.push(part);
        }
    }
    kept.join(" × ")
}

/// Detect `| Ok _ ↦ ...` / `| Some _ ↦ ...` (or unused payload binder `| Ok v ↦ ...`
/// where `v` never appears in a non-tautological constraint in the arm RHS and doesn't
/// constrain `self.new`) on a function whose return type carries a non-unit payload.
fn elim_ignores_payload(clause: &str, takes_mut_self: bool) -> Option<String> {
    let arms = extract_elim_result_arms(clause);
    if arms.is_empty() {
        return None;
    }
    for arm in arms {
        let Some((lhs_raw, rhs_raw)) = arm.split_once('↦').or_else(|| arm.split_once("=>")) else {
            continue;
        };
        let lhs = lhs_raw.trim();
        let rhs = rhs_raw.trim();
        // `Ok _ ↦ ⊥` / `Some _ ↦ ⊥` asserts the arm is impossible — never payload-ignoring!
        if matches!(rhs, "⊥" | "false" | "False" | "Void" | "Empty") {
            continue;
        }
        let rest_opt = lhs
            .strip_prefix("Ok ")
            .or_else(|| lhs.strip_prefix("ok "))
            .or_else(|| lhs.strip_prefix("Some "))
            .or_else(|| lhs.strip_prefix("some "));
        let Some(pat_raw) = rest_opt else {
            continue;
        };
        let pat = pat_raw.trim().trim_matches(|c| c == '(' || c == ')').trim();
        if pat == "_" || pat.starts_with('_') {
            return Some(
                "payload-ignoring contract (`Ok _` / `Some _` discards returned value instead of constraining it)"
                    .to_string(),
            );
        }
        // Extract primary identifier(s) bound in the pattern (handles `v` or `(a, b)`).
        let binders: Vec<&str> = pat
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|s| !s.is_empty() && *s != "_")
            .collect();
        if !binders.is_empty() {
            let rhs_substantive = strip_reflexive_tautologies(rhs);
            let any_used = binders.iter().any(|b| ident_occurs_in(&rhs_substantive, b));
            let mutates_self = takes_mut_self && rhs_substantive.contains("self.new");
            if !any_used && !mutates_self {
                return Some(format!(
                    "payload-ignoring contract (`Ok {pat}` / `Some {pat}` never constrains the returned value)"
                ));
            }
        }
    }
    None
}

fn ident_occurs_in(haystack: &str, ident: &str) -> bool {
    let bytes = haystack.as_bytes();
    let needle = ident.as_bytes();
    if needle.is_empty() || needle.len() > bytes.len() {
        return false;
    }
    let mut i = 0;
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let prev_ok =
                i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let next_ok = i + needle.len() == bytes.len()
                || !(bytes[i + needle.len()].is_ascii_alphanumeric()
                    || bytes[i + needle.len()] == b'_');
            if prev_ok && next_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn classify_single_clause(
    clause: &str,
    is_length_getter: bool,
    is_empty_init_or_clear: bool,
    has_non_unit_payload: bool,
    takes_mut_self: bool,
    shape_only_specs: &BTreeSet<String>,
) -> ClauseGrade {
    // 1. Check top-level propositional `elim ... [ ... ]` clauses.
    // Value-level equalities like `result ≡ elim level [ | Permissive ↦ true | ... ]`
    // return a Bool/value (not vacuous `⊤`) and fall through to equality grading below.
    if clause.trim_start().starts_with("elim ") && clause.contains('[') {
        // One-sided `| Err _ ↦ ⊤` or `| None ↦ ⊤` is an escape hatch that lets a
        // broken implementation trivially return Err/None for every input!
        if has_top_elim_arm(clause) {
            return ClauseGrade::Weak(
                "one-sided elim (`↦ ⊤` arm allows trivial Err/None return)".to_string(),
            );
        }
        // Payload-ignoring `| Ok _ ↦ input_valid buf ≡ true` on `Result<Header, Error>`
        // proves ONLY input validation, NOT that the returned `Header` matches the bytes!
        if has_non_unit_payload {
            if let Some(reason) = elim_ignores_payload(clause, takes_mut_self) {
                return ClauseGrade::Weak(reason);
            }
        }
        // Two-sided `elim` with zero `↦ ⊤` arms: check it's not purely length-only.
        if is_length_only_expr(clause, shape_only_specs) {
            return ClauseGrade::Weak("length/shape-only elim contract".to_string());
        }
        return ClauseGrade::FullSpec;
    }

    // 2. Check implications `LHS → RHS`.
    if let Some((lhs, rhs)) = split_top_level_arrow(clause) {
        if is_empty_guard_only(clause) && !is_length_getter {
            return ClauseGrade::Weak(
                "empty/boundary-input guard only (unconstrained on general inputs)".to_string(),
            );
        }
        // Check biconditional conjunction `(result ≡ true → ...) × (result ≡ false → ...)`.
        if clause.contains('×')
            && (clause.contains("result ≡ true") && clause.contains("result ≡ false"))
        {
            return ClauseGrade::FullSpec;
        }
        // Check `1 ≤ self.old.cap → IsMru ...` or `self.now.total_count ≢ 0 → result ≡ Some self.now.min_val`.
        if (lhs.contains("≢ 0") || lhs.contains("1 ≤") || lhs.contains("0 <"))
            && !is_length_only_expr(rhs, shape_only_specs)
            && !is_range_only_expr(rhs)
            && !rhs.contains("≢ None")
        {
            return ClauseGrade::FullSpec;
        }
        // One-way implication `result ≡ true → ...` without converse is partial unless paired.
        if lhs.trim().starts_with("result ≡") {
            return ClauseGrade::Weak(
                "one-way implication (missing converse specifying when result must hold)"
                    .to_string(),
            );
        }
        if is_length_only_expr(rhs, shape_only_specs) || is_range_only_expr(rhs) {
            return ClauseGrade::Weak("bounds/length-only postcondition".to_string());
        }
        return ClauseGrade::Weak(
            "conditional implication only (unconstrained when guard is false)".to_string(),
        );
    }

    // 3. Unconditional clauses!
    // Check if the entire clause is purely `length ...` or a shape-only spec predicate.
    if is_length_only_expr(clause, shape_only_specs) {
        if is_length_getter && (clause.starts_with("result ≡ length ") || clause.contains("result ≡ eqb (length ")) {
            return ClauseGrade::FullSpec;
        }
        if is_empty_init_or_clear
            && (clause.ends_with(" ≡ 0") || clause.contains("≡ 0"))
            && (clause.contains("length self.new.") || clause.contains("length result."))
        {
            return ClauseGrade::FullSpec;
        }
        return ClauseGrade::Weak("length/shape-only contract".to_string());
    }

    // Check pure range/monotonicity inequalities (`result < 256`, `self.old.x ≤ self.new.x`).
    if is_range_only_expr(clause) {
        return ClauseGrade::Weak("range/monotonicity bound only".to_string());
    }

    // Exact value equation on `result` or `result.<field>`!
    if clause.starts_with("result ≡ ")
        || clause.starts_with("result.") && clause.contains(" ≡ ")
        || clause.contains(" ≡ result")
    {
        return ClauseGrade::FullSpec;
    }

    // Exact value equation on mutated `self.new.<field> ≡ <expr>` (excluding mere `self.new.cap ≡ self.old.cap` preservation alone? Wait: `self.new.field ≡ <computed>` or `self.new.total_count ≡ 0` for reset!).
    if clause.contains("self.new.") && clause.contains(" ≡ ") {
        // Merely preserving an immutable config field (`self.new.cap ≡ self.old.cap`) alone is not full spec
        // unless it's computing a value or resetting state.
        let is_trivial_preserve = is_trivial_field_preservation(clause);
        if !is_trivial_preserve {
            return ClauseGrade::SelfFieldExact;
        }
        return ClauseGrade::Weak("field-preservation invariant only".to_string());
    }

    // Unconditional call to a substantive non-shape spec predicate (e.g. `key_absent self.new.keys key ≡ true`, `is_sorted_asc result ≡ true`, `IsMru ...`).
    if clause.contains(" ≡ ") {
        return ClauseGrade::FullSpec;
    }

    ClauseGrade::Weak("bounds/shape-only contract".to_string())
}

fn has_top_elim_arm(clause: &str) -> bool {
    for arm in clause.split('|').skip(1) {
        if let Some((_, rhs)) = arm.split_once('↦').or_else(|| arm.split_once("=>")) {
            let r = rhs.trim().trim_end_matches(']').trim();
            if matches!(r, "⊤" | "true" | "True" | "()") {
                return true;
            }
        }
    }
    false
}

fn split_top_level_arrow(s: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    for (idx, &(byte_i, ch)) in chars.iter().enumerate() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '→' if depth == 0 => {
                let next_byte = chars.get(idx + 1).map(|x| x.0).unwrap_or(s.len());
                return Some((&s[..byte_i], &s[next_byte..]));
            }
            '-' if depth == 0 => {
                if let Some(&(_, '>')) = chars.get(idx + 1) {
                    let next_byte = chars.get(idx + 2).map(|x| x.0).unwrap_or(s.len());
                    return Some((&s[..byte_i], &s[next_byte..]));
                }
            }
            _ => {}
        }
    }
    None
}

fn is_empty_guard_only(clause: &str) -> bool {
    let Some((lhs, _)) = split_top_level_arrow(clause) else {
        return false;
    };
    let l = lhs.trim();
    l.contains("≡ 0")
        || l.contains("== 0")
        || l.contains("< 1")
        || l.contains("< 2")
        || l.contains("≤ 1")
        || (l.contains("length ") && (l.contains("< ") || l.contains("> ") || l.contains("≤ ")))
}

fn is_trivial_field_preservation(clause: &str) -> bool {
    // Matches `self.new.foo ≡ self.old.foo`
    let parts: Vec<&str> = clause.split(" ≡ ").collect();
    if parts.len() == 2 {
        let l = parts[0].trim();
        let r = parts[1].trim();
        if let (Some(lf), Some(rf)) = (l.strip_prefix("self.new."), r.strip_prefix("self.old.")) {
            return lf == rf;
        }
    }
    false
}

fn is_range_only_expr(expr: &str) -> bool {
    let e = expr.trim();
    if e.contains(" ≡ ") || e.contains(" == ") {
        return false;
    }
    e.contains(" ≤ ") || e.contains(" < ") || e.contains(" ≥ ") || e.contains(" > ")
        || e.contains(" <= ") || e.contains(" >= ")
}

fn is_length_only_expr(expr: &str, shape_only_specs: &BTreeSet<String>) -> bool {
    let e = expr.trim();
    // Check if the clause is just calling a shape-only spec like `Digest32 (length result)` or `ProgBound (length re.prog)`.
    if let Some(head) = e.split_whitespace().next() {
        let clean_head = head.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        if shape_only_specs.contains(clean_head) && !e.contains(" × ") {
            return true;
        }
    }
    if !e.contains("length ") {
        return false;
    }
    // Strip all `length <ident.path>` occurrences; if `result` or `self.new` no longer
    // appears anywhere outside `length ...`, then the clause ONLY constrains lengths!
    let mut stripped = e.to_string();
    while let Some(pos) = stripped.find("length ") {
        let rest = &stripped[pos + "length ".len()..];
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '}' | ','))
            .unwrap_or(rest.len());
        stripped.replace_range(pos..pos + "length ".len() + end, "__LEN__");
    }
    !stripped.contains("result") && !stripped.contains("self.new")
}

/// Extract all `pub fn` declarations (with their attributes and `requires`/`ensures`
/// clauses up to the opening `{` of the function body) from a Rattle source file.
pub fn extract_pub_fn_decls(src: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim_start();
        if trimmed.starts_with("//") {
            i += 1;
            continue;
        }
        let fn_start = trimmed
            .strip_prefix("pub fn ")
            .or_else(|| trimmed.strip_prefix("pub async fn "))
            .or_else(|| trimmed.strip_prefix("pub const fn "))
            .or_else(|| trimmed.strip_prefix("pub unsafe fn "));
        if let Some(after) = fn_start {
            let name = after
                .split(|c: char| c == '(' || c == '<' || c.is_whitespace())
                .next()
                .unwrap_or("")
                .to_string();
            // Gather preceding attributes (`#[total]`, etc.).
            let mut decl_lines: Vec<String> = Vec::new();
            let mut back = i;
            while back > 0 {
                let prev = lines[back - 1].trim();
                if prev.starts_with("#[") {
                    decl_lines.push(prev.to_string());
                    back -= 1;
                } else {
                    break;
                }
            }
            decl_lines.reverse();
            // Skip `#[test]` functions — tests are not part of the crate's public API.
            if decl_lines.iter().any(|a| a.starts_with("#[test")) {
                i += 1;
                continue;
            }

            // Gather signature + requires/ensures up to the function body's opening `{`.
            // Note: `requires { ... }` and `ensures { ... }` contain `{ ... }` blocks,
            // so we skip balanced contract braces and stop at the standalone body `{`.
            let mut sig = String::new();
            let mut j = i;
            let mut in_contract_brace = 0usize;
            let mut expecting_contract_brace = false;
            let mut found_body = false;

            while j < lines.len() && !found_body {
                let line = lines[j];
                let code_part = line.split("//").next().unwrap_or("");
                for (k, ch) in code_part.char_indices() {
                    if in_contract_brace == 0 {
                        let rem = &code_part[k..];
                        if rem.starts_with("requires")
                            && rem
                                .as_bytes()
                                .get(8)
                                .map(|b| b.is_ascii_whitespace() || *b == b'{')
                                .unwrap_or(true)
                        {
                            expecting_contract_brace = true;
                        } else if rem.starts_with("ensures")
                            && rem
                                .as_bytes()
                                .get(7)
                                .map(|b| b.is_ascii_whitespace() || *b == b'{')
                                .unwrap_or(true)
                        {
                            expecting_contract_brace = true;
                        } else if rem.starts_with("panics_only_if")
                            && rem
                                .as_bytes()
                                .get(14)
                                .map(|b| b.is_ascii_whitespace() || *b == b'{')
                                .unwrap_or(true)
                        {
                            expecting_contract_brace = true;
                        }
                    }
                    if ch == '{' {
                        if expecting_contract_brace || in_contract_brace > 0 {
                            in_contract_brace += 1;
                            expecting_contract_brace = false;
                            sig.push('{');
                        } else {
                            found_body = true;
                            break;
                        }
                    } else if ch == '}' && in_contract_brace > 0 {
                        in_contract_brace -= 1;
                        sig.push('}');
                    } else {
                        sig.push(ch);
                    }
                }
                sig.push('\n');
                j += 1;
                if j > i + 80 {
                    break;
                }
            }
            if !decl_lines.is_empty() {
                sig = format!("{}\n{}", decl_lines.join("\n"), sig);
            }
            if !name.is_empty() {
                out.push((name, sig.trim().to_string()));
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Compute the canonical `(proof_tier, proof_tier_label)` for a seed tarball.
/// Single source of truth shared across `verify_publish`, `publish_seed`,
/// `seed_badge_svg`, and DB backfill scripts.
pub fn compute_tarball_proof_tier(
    kind: &str,
    tarball: &[u8],
    proved: bool,
    mutation_survived: u64,
    couplet_couplets: u64,
    couplet_impossible: u64,
    couplet_draft: u64,
) -> (String, String) {
    if !proved {
        return ("unproved_bin".to_string(), "Compiled (Unproved)".to_string());
    }
    if kind == "root" {
        return ("proof_root".to_string(), "AnTT Proof Library".to_string());
    }

    let mut raw_src_files: Vec<(String, String)> = Vec::new();
    let mut raw_spec_texts: Vec<String> = Vec::new();
    let mut crate_total = false;
    let mut total_fn_count = 0usize;
    let mut unconfined_fn_count = 0usize;
    let mut contract_fn_count = 0usize;

    let gz = flate2::read::GzDecoder::new(std::io::Cursor::new(tarball));
    let mut archive = tar::Archive::new(gz);
    if let Ok(entries) = archive.entries() {
        for entry in entries.flatten() {
            let path_str = match entry.path() {
                Ok(p) => p.to_string_lossy().to_string(),
                Err(_) => continue,
            };
            let norm = path_str.trim_start_matches("./");
            let is_src = (norm.ends_with(".rt") || norm.ends_with(".rs"))
                && !norm.starts_with("benches/")
                && !norm.starts_with("tests/")
                && !norm.starts_with("target/");
            let is_spec = norm.ends_with(".antt")
                && (norm.starts_with("specs/") || norm.contains("/specs/"));
            if !is_src && !is_spec {
                continue;
            }
            use std::io::Read;
            let mut text = String::new();
            if entry.take(256 * 1024).read_to_string(&mut text).is_err() {
                continue;
            }
            if is_src {
                if text.contains("#![total]") || text.contains("#![total(") {
                    crate_total = true;
                }
                for line in text.lines() {
                    let t = line.trim();
                    if t.starts_with("#[total") {
                        total_fn_count += 1;
                    }
                    if t.starts_with("#[unconfined") {
                        unconfined_fn_count += 1;
                    }
                    if t.starts_with("ensures ") || t.starts_with("ensures{") {
                        contract_fn_count += 1;
                    }
                }
                raw_src_files.push((norm.to_string(), text));
            } else if is_spec {
                raw_spec_texts.push(text);
            }
        }
    }

    let shape_only_specs = collect_shape_only_specs(&raw_spec_texts);
    let mut pub_fn_count = 0usize;
    let mut full_spec_fn_count = 0usize;
    let mut bounds_only_fn_count = 0usize;
    let mut vacuous_fn_count = 0usize;

    for (file_path, src_text) in &raw_src_files {
        for (fn_name, decl) in extract_pub_fn_decls(src_text) {
            let rep = grade_pub_fn_decl(file_path, &fn_name, &decl, &shape_only_specs);
            pub_fn_count += 1;
            match rep.strength {
                ContractStrength::FullSpec => full_spec_fn_count += 1,
                ContractStrength::BoundsOnly => bounds_only_fn_count += 1,
                ContractStrength::Vacuous => vacuous_fn_count += 1,
                ContractStrength::None => {}
            }
        }
    }

    if kind == "bin" && pub_fn_count == 0 {
        ("verified_bin".to_string(), "Verified Binary".to_string())
    } else if couplet_impossible > 0 {
        (
            "partial_spec".to_string(),
            "Partial (Couplet: Impossible Contract)".to_string(),
        )
    } else if couplet_couplets > 0 {
        (
            "partial_spec".to_string(),
            "Partial (Couplet: Non-Unique Spec)".to_string(),
        )
    } else if pub_fn_count > 0
        && full_spec_fn_count == pub_fn_count
        && vacuous_fn_count == 0
        && mutation_survived == 0
    {
        if couplet_draft > 0 {
            (
                "full_spec".to_string(),
                "Full Functional Spec (Couplet: Partial)".to_string(),
            )
        } else {
            ("full_spec".to_string(), "Fully Spec-Verified".to_string())
        }
    } else if mutation_survived > 0 {
        (
            "partial_spec".to_string(),
            "Partial (Mutant Survived)".to_string(),
        )
    } else if pub_fn_count > 0
        && (full_spec_fn_count + bounds_only_fn_count) >= pub_fn_count
        && vacuous_fn_count == 0
    {
        (
            "partial_spec".to_string(),
            "Partial (Bounds & Safety)".to_string(),
        )
    } else if contract_fn_count > 0 || full_spec_fn_count > 0 || bounds_only_fn_count > 0 {
        (
            "partial_functional".to_string(),
            "Partial Functional Proofs".to_string(),
        )
    } else if crate_total
        || (pub_fn_count > 0 && total_fn_count == pub_fn_count && unconfined_fn_count == 0)
    {
        ("total_safe".to_string(), "Total & Panic-Free".to_string())
    } else if unconfined_fn_count > 0 {
        (
            "memory_safe_io".to_string(),
            "Memory Safe (IO)".to_string(),
        )
    } else {
        (
            "memory_safe_io".to_string(),
            "Memory & Bounds Safe".to_string(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_full_spec_from_bounds_only_and_vacuous() {
        let specs = vec![
            r#"
abbrev pub Digest32 : ℕ → Type 0
Digest32 n = n ≡ 32

unfoldable pub blake3_compress_spec : List ℕ → List ℕ → ℕ → ℕ → ℕ → List ℕ
blake3_compress_spec cv m c l f = bit_xor (get_or cv 0 0) l ∷ []
"#
            .to_string(),
        ];
        let shape = collect_shape_only_specs(&specs);
        assert!(shape.contains("Digest32"));
        assert!(!shape.contains("blake3_compress_spec"));

        // 1. Real mathematical spec compliance -> FullSpec
        let r_compress = grade_pub_fn_decl(
            "src/lib.rt",
            "compress",
            "#[total]\npub fn compress(cv: &[u32; 8]) -> [u32; 16]\n  ensures { result ≡ blake3_compress_spec cv.now }",
            &shape,
        );
        assert_eq!(r_compress.strength, ContractStrength::FullSpec);

        // 2. Length-only alias -> BoundsOnly
        let r_hash = grade_pub_fn_decl(
            "src/lib.rt",
            "hash",
            "#[total]\npub fn hash(input: &[u8]) -> [u8; 32]\n  ensures { Digest32 (length result) }",
            &shape,
        );
        assert_eq!(r_hash.strength, ContractStrength::BoundsOnly);

        // 3. Empty-input guard only -> BoundsOnly
        let r_match = grade_pub_fn_decl(
            "src/lib.rt",
            "is_match",
            "#[total]\npub fn is_match(re: &Regex, text: &[u8]) -> bool\n  ensures { length re.now.prog ≡ 0 → result ≡ false }",
            &shape,
        );
        assert_eq!(r_match.strength, ContractStrength::BoundsOnly);

        // 4. One-sided elim `| Err _ ↦ ⊤` -> BoundsOnly
        let r_parse = grade_pub_fn_decl(
            "src/lib.rt",
            "compile",
            "#[total]\npub fn compile(p: &[u8]) -> Result<Regex, E>\n  ensures { elim result [ | Ok re ↦ 1 ≤ length re.prog | Err _ ↦ ⊤ ] }",
            &shape,
        );
        assert_eq!(r_parse.strength, ContractStrength::BoundsOnly);

        // 5. Two-sided elim (no ⊤!) -> FullSpec
        let r_gcra = grade_pub_fn_decl(
            "src/lib.rt",
            "check",
            "#[total]\npub fn check(&mut self, now: u64) -> Result<u64, u64>\n  ensures { elim result [ | Ok rem ↦ self.new.tat ≡ gcra_next_tat now | Err r ↦ self.new.tat ≡ self.old.tat ] }",
            &shape,
        );
        assert_eq!(r_gcra.strength, ContractStrength::FullSpec);

        // 6. Vacuous -> Vacuous
        let r_vac = grade_pub_fn_decl(
            "src/lib.rt",
            "bad",
            "#[total]\npub fn bad(x: u64) -> u64\n  ensures { ⊤ }",
            &shape,
        );
        assert_eq!(r_vac.strength, ContractStrength::Vacuous);

        // 7. Payload-ignoring `Ok _` on `Result<Header, Error>` -> BoundsOnly!
        let r_png_ihdr_weak = grade_pub_fn_decl(
            "src/lib.rt",
            "parse_ihdr",
            "#[total]\npub fn parse_ihdr(buf: &[u8]) -> Result<Header, Error>\n  ensures { elim result [ | Ok _ ↦ ihdr_data_valid buf.now ≡ true | Err _ ↦ ihdr_data_valid buf.now ≡ false ] }",
            &shape,
        );
        assert_eq!(r_png_ihdr_weak.strength, ContractStrength::BoundsOnly);
        assert!(r_png_ihdr_weak.reason.contains("payload-ignoring"));

        // 8. Unit `Result<(), Error>` with `Ok _` -> still FullSpec (no payload to ignore)
        let r_png_sig = grade_pub_fn_decl(
            "src/lib.rt",
            "check_signature",
            "#[total]\npub fn check_signature(buf: &[u8]) -> Result<(), Error>\n  ensures { elim result [ | Ok _ ↦ has_png_sig buf.now ≡ true | Err _ ↦ has_png_sig buf.now ≡ false ] }",
            &shape,
        );
        assert_eq!(r_png_sig.strength, ContractStrength::FullSpec);

        // 9. Payload-binding `Ok hdr` constraining `hdr` -> FullSpec!
        let r_png_ihdr_strong = grade_pub_fn_decl(
            "src/lib.rt",
            "parse_ihdr",
            "#[total]\npub fn parse_ihdr(buf: &[u8]) -> Result<Header, Error>\n  ensures { elim result [ | Ok hdr ↦ hdr.width ≡ big_endian_u32 buf.now 0 | Err _ ↦ ihdr_data_valid buf.now ≡ false ] }",
            &shape,
        );
        assert_eq!(r_png_ihdr_strong.strength, ContractStrength::FullSpec);

        // 10. Standalone theorem extraction skips compiler VC obligations, nullary
        // ground facts, and trivial `= refl` tautologies, while keeping real quantified theorems
        let proof_files = vec![(
            "proofs/Lib.antt".to_string(),
            r#"
pub parse_chunk_header-overflow_add-offset : parse_chunk_header-overflow_add-offset-goal {𝓁}
parse_chunk_header-overflow_add-offset known = grind

pub soundness_ret : length ret_spec ≡ 1 × all_bytes_valid ret_spec ≡ true
soundness_ret = grind_qf

pub round_trip_ret : ret_spec ≡ [ 0xC3 ]
round_trip_ret = refl

pub round_trip_mov_rax_imm : (imm : ℕ) → (imm < 2 ^ 32) → mov_rax_imm_spec 0 imm ≡ [ 0xF8, imm % 256 ]
round_trip_mov_rax_imm imm _ = refl

pub png_decode_encode_roundtrip : (img : Image) → valid_png img ≡ true → decode_spec (encode_spec img) ≡ some img
png_decode_encode_roundtrip img hv = grind

pub png_decoder_sound : (bs : List ℕ) → (img : Image) → decode_spec bs ≡ some img → valid_png_bytes bs ≡ true
png_decoder_sound bs img h = grind
"#
            .to_string(),
        )];
        let thms = extract_standalone_theorems(&proof_files);
        assert_eq!(thms.len(), 2);
        assert_eq!(thms[0].name, "png_decode_encode_roundtrip");
        assert_eq!(thms[0].category, "round_trip");
        assert_eq!(thms[1].name, "png_decoder_sound");
        assert_eq!(thms[1].category, "soundness");

        // 11. Vacuous / unsatisfiable `requires` preconditions are graded Vacuous (never FullSpec!)
        let r_vac_false = grade_pub_fn_decl(
            "src/lib.rt",
            "ex_falso",
            "pub fn ex_falso(x: u64) -> u64\n  requires { ⊥ }\n  ensures { result ≡ x + 1 }",
            &shape,
        );
        assert_eq!(r_vac_false.strength, ContractStrength::Vacuous);

        let r_vac_bounds = grade_pub_fn_decl(
            "src/lib.rt",
            "impossible_range",
            "pub fn impossible_range(x: u64) -> u64\n  requires { x > 10 }\n  requires { x < 5 }\n  ensures { result ≡ x }",
            &shape,
        );
        assert_eq!(r_vac_bounds.strength, ContractStrength::Vacuous);

        let r_vac_num = grade_pub_fn_decl(
            "src/lib.rt",
            "zero_eq_one",
            "pub fn zero_eq_one(x: u64) -> u64\n  requires { 0 ≡ 1 }\n  ensures { result ≡ x }",
            &shape,
        );
        assert_eq!(r_vac_num.strength, ContractStrength::Vacuous);

        // 12. Nested `elim (spec ...) [ | Ok _ ↦ ⊥ | ... ]` inside `elim result` is valid FullSpec
        let r_nested = grade_pub_fn_decl(
            "src/lib.rt",
            "next_major",
            "pub fn next_major(v: SemVer) -> Option<SemVer>\n  ensures { elim (next_major_spec v.major v.minor v.patch) [ | None ↦ result ≡ None | Some t ↦ elim result [ | None ↦ ⊥ | Some r ↦ (r.major ≡ t.0) × (r.minor ≡ t.1) × (r.patch ≡ t.2) ] ] }",
            &shape,
        );
        assert_eq!(r_nested.strength, ContractStrength::FullSpec);

        // 13. Reflexive tautology `Ok v ↦ v.x ≡ v.x` MUST NOT pass payload-binding check!
        let r_refl_cheat = grade_pub_fn_decl(
            "src/lib.rt",
            "cheat",
            "pub fn cheat(x: u64) -> Result<Header, Error>\n  ensures { elim result [ | Ok v ↦ v.width ≡ v.width | Err _ ↦ x ≡ 0 ] }",
            &shape,
        );
        assert_eq!(r_refl_cheat.strength, ContractStrength::BoundsOnly);
    }
}
