#![forbid(unsafe_code)]
#![deny(clippy::all)]

//! SigmaOS device event processor, rules engine, and persistent device naming.

use std::collections::BTreeMap;
use std::fmt;

/// Typed errors for device event and rule processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdevError {
    /// Invalid or unsafe uevent payload.
    InvalidUevent(String),
    /// Syntax or semantic error in a rules file at a 1-based line number.
    ParseRule { line: usize, message: String },
}

impl fmt::Display for UdevError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUevent(msg) => write!(f, "invalid uevent: {msg}"),
            Self::ParseRule { line, message } => {
                write!(f, "rule parse error at line {line}: {message}")
            }
        }
    }
}

impl std::error::Error for UdevError {}

/// Kernel device event representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uevent {
    pub action: String,
    pub devpath: String,
    pub subsystem: String,
    pub devname: Option<String>,
    pub seqnum: Option<u64>,
    pub properties: BTreeMap<String, String>,
}

impl Uevent {
    /// Parse key=value uevent lines, rejecting unsafe paths or missing required fields.
    pub fn parse(input: &str) -> Result<Self, UdevError> {
        let mut props = BTreeMap::new();
        for raw_line in input.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line
                .split_once('=')
                .ok_or_else(|| UdevError::InvalidUevent(format!("missing '=' in '{line}'")))?;
            let key = k.trim();
            let val = v.trim();
            if key.is_empty() {
                return Err(UdevError::InvalidUevent("empty property key".to_string()));
            }
            props.insert(key.to_string(), val.to_string());
        }

        let action = props
            .get("ACTION")
            .filter(|s| !s.is_empty())
            .cloned()
            .ok_or_else(|| UdevError::InvalidUevent("missing ACTION".to_string()))?;
        let devpath = props
            .get("DEVPATH")
            .filter(|s| s.starts_with('/') && !contains_traversal(s))
            .cloned()
            .ok_or_else(|| UdevError::InvalidUevent("invalid or missing DEVPATH".to_string()))?;
        let subsystem = props
            .get("SUBSYSTEM")
            .filter(|s| !s.is_empty())
            .cloned()
            .ok_or_else(|| UdevError::InvalidUevent("missing SUBSYSTEM".to_string()))?;

        let devname = match props.get("DEVNAME") {
            Some(name) if name.is_empty() || name.starts_with('/') || contains_traversal(name) => {
                return Err(UdevError::InvalidUevent(format!("unsafe DEVNAME '{name}'")));
            }
            Some(name) => Some(name.clone()),
            None => None,
        };

        let seqnum = match props.get("SEQNUM") {
            Some(raw) => Some(
                raw.parse::<u64>()
                    .map_err(|_| UdevError::InvalidUevent(format!("invalid SEQNUM '{raw}'")))?,
            ),
            None => None,
        };

        Ok(Self {
            action,
            devpath,
            subsystem,
            devname,
            seqnum,
            properties: props,
        })
    }

    /// Return the terminal device node name (e.g. `sda1` from `/devices/.../sda1`).
    pub fn kernel_name(&self) -> &str {
        self.devpath.rsplit('/').next().unwrap_or("")
    }
}

fn contains_traversal(path: &str) -> bool {
    path.split('/').any(|seg| seg == "..")
}

/// Supported rule operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Eq,
    Ne,
    Assign,
    Append,
}

/// Single match or assignment clause in a udev rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause {
    pub key: String,
    pub op: Operator,
    pub value: String,
}

/// Parsed single-line udev rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UdevRule {
    pub line_number: usize,
    pub matches: Vec<Clause>,
    pub assignments: Vec<Clause>,
}

/// Outcome of evaluating a rule set against a `Uevent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalResult {
    pub name: Option<String>,
    pub symlinks: Vec<String>,
    pub owner: Option<String>,
    pub group: Option<String>,
    pub mode: Option<String>,
    pub env: BTreeMap<String, String>,
    pub matched_lines: Vec<usize>,
}

/// Parse a multi-line udev rules file.
pub fn parse_rules(input: &str) -> Result<Vec<UdevRule>, UdevError> {
    let mut rules = Vec::new();
    for (idx, raw_line) in input.lines().enumerate() {
        let line_number = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tokens = split_rule_clauses(line, line_number)?;
        let mut matches = Vec::new();
        let mut assignments = Vec::new();
        for tok in tokens {
            let clause = parse_clause(&tok, line_number)?;
            match clause.op {
                Operator::Eq | Operator::Ne => matches.push(clause),
                Operator::Assign | Operator::Append => assignments.push(clause),
            }
        }
        if matches.is_empty() && assignments.is_empty() {
            return Err(UdevError::ParseRule {
                line: line_number,
                message: "empty rule".to_string(),
            });
        }
        rules.push(UdevRule {
            line_number,
            matches,
            assignments,
        });
    }
    Ok(rules)
}

fn split_rule_clauses(line: &str, line_number: usize) -> Result<Vec<String>, UdevError> {
    let mut clauses = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                cur.push(ch);
            }
            ',' if !in_quotes => {
                let trimmed = cur.trim();
                if !trimmed.is_empty() {
                    clauses.push(trimmed.to_string());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if in_quotes {
        return Err(UdevError::ParseRule {
            line: line_number,
            message: "unterminated quote".to_string(),
        });
    }
    let trimmed = cur.trim();
    if !trimmed.is_empty() {
        clauses.push(trimmed.to_string());
    }
    Ok(clauses)
}

fn parse_clause(token: &str, line_number: usize) -> Result<Clause, UdevError> {
    let ops = [
        ("==", Operator::Eq),
        ("!=", Operator::Ne),
        ("+=", Operator::Append),
        ("=", Operator::Assign),
    ];
    for (sym, op) in ops {
        if let Some((raw_key, raw_val)) = token.split_once(sym) {
            let key = raw_key.trim();
            let val = raw_val.trim();
            if key.is_empty() {
                return Err(UdevError::ParseRule {
                    line: line_number,
                    message: format!("empty key in '{token}'"),
                });
            }
            let unquoted = val
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| UdevError::ParseRule {
                    line: line_number,
                    message: format!("value must be double-quoted in '{token}'"),
                })?;
            return Ok(Clause {
                key: key.to_string(),
                op,
                value: unquoted.to_string(),
            });
        }
    }
    Err(UdevError::ParseRule {
        line: line_number,
        message: format!("missing operator in '{token}'"),
    })
}

/// Evaluate parsed rules against a `Uevent`.
pub fn evaluate_rules(rules: &[UdevRule], event: &Uevent) -> EvalResult {
    let mut result = EvalResult {
        name: event.devname.clone(),
        symlinks: Vec::new(),
        owner: None,
        group: None,
        mode: None,
        env: BTreeMap::new(),
        matched_lines: Vec::new(),
    };

    for rule in rules {
        if !rule_matches(rule, event, &result.env) {
            continue;
        }
        result.matched_lines.push(rule.line_number);
        for assign in &rule.assignments {
            apply_assignment(assign, event, &mut result);
        }
    }
    result
}

fn rule_matches(rule: &UdevRule, event: &Uevent, eval_env: &BTreeMap<String, String>) -> bool {
    rule.matches.iter().all(|clause| {
        let actual = resolve_match_value(&clause.key, event, eval_env);
        let eq = actual
            .map(|val| wildcard_match(&clause.value, val))
            .unwrap_or(false);
        match clause.op {
            Operator::Eq => eq,
            Operator::Ne => !eq,
            _ => false,
        }
    })
}

fn resolve_match_value<'a>(
    key: &str,
    event: &'a Uevent,
    eval_env: &'a BTreeMap<String, String>,
) -> Option<&'a str> {
    match key {
        "ACTION" => Some(event.action.as_str()),
        "SUBSYSTEM" => Some(event.subsystem.as_str()),
        "DEVPATH" => Some(event.devpath.as_str()),
        "KERNEL" => Some(event.kernel_name()),
        _ if key.starts_with("ENV{") && key.ends_with('}') => {
            let env_key = &key[4..key.len() - 1];
            eval_env
                .get(env_key)
                .or_else(|| event.properties.get(env_key))
                .map(String::as_str)
        }
        _ => event.properties.get(key).map(String::as_str),
    }
}

fn apply_assignment(clause: &Clause, event: &Uevent, result: &mut EvalResult) {
    let expanded = expand_placeholders(&clause.value, event);
    match clause.key.as_str() {
        "NAME" => result.name = Some(expanded),
        "OWNER" => result.owner = Some(expanded),
        "GROUP" => result.group = Some(expanded),
        "MODE" => result.mode = Some(expanded),
        "SYMLINK" => {
            if clause.op == Operator::Assign {
                result.symlinks.clear();
            }
            for item in expanded.split_whitespace() {
                if !item.is_empty() && !contains_traversal(item) && !item.starts_with('/') {
                    result.symlinks.push(item.to_string());
                }
            }
        }
        k if k.starts_with("ENV{") && k.ends_with('}') => {
            let env_key = k[4..k.len() - 1].to_string();
            result.env.insert(env_key, expanded);
        }
        _ => {}
    }
}

fn expand_placeholders(template: &str, event: &Uevent) -> String {
    let mut out = template.replace("%k", event.kernel_name());
    if let Some(serial) = event.properties.get("ID_SERIAL") {
        out = out.replace("$env{ID_SERIAL}", serial);
    }
    out
}

/// Simple `*` glob matcher for udev match clauses.
fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0, 0);
    let (mut star_p, mut star_t) = (None, 0);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_p = Some(pi);
            star_t = ti;
            pi += 1;
        } else if let Some(sp) = star_p {
            pi = sp + 1;
            star_t += 1;
            ti = star_t;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_uevent_and_evaluate_rules_happy_path() {
        let raw_event = "\
ACTION=add
DEVPATH=/devices/pci0000:00/nvme0n1
SUBSYSTEM=block
DEVNAME=nvme0n1
SEQNUM=42
ID_SERIAL=SIGMA_NVME_01
";
        let raw_rules = r#"
# Persistent disk symlink and permissions
ACTION=="add", SUBSYSTEM=="block", KERNEL=="nvme*", SYMLINK+="disk/by-id/$env{ID_SERIAL}", GROUP="disk", MODE="0660"
"#;
        let event = Uevent::parse(raw_event).expect("valid uevent");
        let rules = parse_rules(raw_rules).expect("valid rules");
        let res = evaluate_rules(&rules, &event);

        assert_eq!(res.name.as_deref(), Some("nvme0n1"));
        assert_eq!(res.symlinks, vec!["disk/by-id/SIGMA_NVME_01"]);
        assert_eq!(res.group.as_deref(), Some("disk"));
        assert_eq!(res.mode.as_deref(), Some("0660"));
        assert_eq!(res.matched_lines, vec![3]);
    }

    #[test]
    fn parse_uevent_rejects_path_traversal_devname() {
        let raw_event = "\
ACTION=add
DEVPATH=/devices/virtual/tty/tty0
SUBSYSTEM=tty
DEVNAME=../etc/passwd
";
        let err = Uevent::parse(raw_event).expect_err("must reject traversal");
        assert!(matches!(err, UdevError::InvalidUevent(_)));
    }

    #[test]
    fn parse_rules_rejects_unquoted_value() {
        let raw_rules = "ACTION==add, MODE=0660\n";
        let err = parse_rules(raw_rules).expect_err("must reject unquoted values");
        assert_eq!(
            err,
            UdevError::ParseRule {
                line: 1,
                message: "value must be double-quoted in 'ACTION==add'".to_string()
            }
        );
    }
}
