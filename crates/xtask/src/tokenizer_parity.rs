//! Explicit tokenizer observations; an oracle baseline is not native parity.
use crate::{Error, Result, oracle};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

/// Bounded original PHP byte fixtures and independently reviewed smoke expectations.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    schema_version: u32,
    upstream_commit: String,
    scope: String,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    source_hex: String,
    eol_hex: String,
    tab_width: u8,
    expected_status: String,
    expected_types: Vec<String>,
    upstream_source: Option<String>,
    upstream_sha256: Option<String>,
}

/// Decode binary fields without interpreting PHP, paths or UTF-8 source data.
fn bytes(hex: &str) -> Result<Vec<u8>> {
    if !hex.len().is_multiple_of(2) || hex.len() > 2 * 1024 * 1024 {
        return Err(Error::Invalid("invalid tokenizer byte field length".into()));
    }
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let digit = |b: u8| (b as char).to_digit(16).map(|v| v as u8);
            digit(pair[0])
                .zip(digit(pair[1]))
                .map(|(a, b)| a * 16 + b)
                .ok_or_else(|| Error::Invalid("invalid tokenizer hex bytes".into()))
        })
        .collect()
}

/// Reject ambiguous, oversized or malformed inputs before invoking the oracle.
fn validate(suite: &Suite, commit: &str) -> Result<()> {
    if suite.schema_version != 1
        || suite.upstream_commit != commit
        || suite.scope.is_empty()
        || suite.cases.is_empty()
        || suite.cases.len() > 64
    {
        return Err(Error::Invalid("invalid tokenizer suite identity".into()));
    }
    let mut ids = BTreeSet::new();
    let mut total = 0usize;
    for case in &suite.cases {
        let source = bytes(&case.source_hex)?;
        let eol = bytes(&case.eol_hex)?;
        total = total.saturating_add(source.len());
        if case.id.is_empty()
            || case.id.len() > 80
            || !ids.insert(&case.id)
            || !case
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || source.len() > 64 * 1024
            || total > 1024 * 1024
            || case.tab_width > 16
            || !matches!(eol.as_slice(), b"\n" | b"\r\n" | b"\r")
            || !matches!(case.expected_status.as_str(), "tokens" | "tokenizer_error")
            || case.expected_types.iter().any(|name| {
                !name.starts_with("T_")
                    || !name
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            })
        {
            return Err(Error::Invalid(
                "invalid tokenizer case or resource bounds".into(),
            ));
        }
    }
    Ok(())
}

/// Validate the lossless tagged PHP value representation, including ordered keys.
fn metadata(value: &Value, depth: usize) -> Result<()> {
    if depth > 128 {
        return Err(Error::Blocked("token metadata nesting exceeded".into()));
    }
    let invalid = || Error::Blocked("invalid tokenizer metadata representation".into());
    match value["kind"].as_str() {
        Some("null") => (),
        Some("bool") if value["value"].is_boolean() => (),
        Some("int") if value["value"].as_i64().is_some() => (),
        Some("bytes") => {
            bytes(value["hex"].as_str().ok_or_else(invalid)?)?;
        }
        Some("array") => {
            for entry in value["entries"].as_array().ok_or_else(invalid)? {
                let pair = entry
                    .as_array()
                    .filter(|v| v.len() == 2)
                    .ok_or_else(invalid)?;
                if !matches!(pair[0]["kind"].as_str(), Some("int" | "bytes")) {
                    return Err(invalid());
                }
                metadata(&pair[0], depth + 1)?;
                metadata(&pair[1], depth + 1)?;
            }
        }
        Some("object") if value["class"] == "PHP_CodeSniffer\\Util\\IgnoreList" => {
            metadata(&value["value"], depth + 1)?;
        }
        _ => return Err(invalid()),
    }
    Ok(())
}

/// Verify token order and derived original-byte ranges without inventing PHP fields.
fn stage(value: &Value, source: &[u8], mapped: bool) -> Result<(usize, BTreeSet<String>)> {
    let invalid =
        || Error::Blocked("invalid tokenizer stage, fields or original-byte ranges".into());
    let tokens = value["tokens"].as_array().ok_or_else(invalid)?;
    if tokens.len() > 100_000 {
        return Err(invalid());
    }
    let mut raw = Vec::new();
    let mut types = BTreeSet::new();
    for (index, token) in tokens.iter().enumerate() {
        let mut names = BTreeSet::new();
        let mut content = None;
        let mut original = None;
        if token["index"].as_u64() != Some(index as u64)
            || token["raw_start"].as_u64() != Some(raw.len() as u64)
        {
            return Err(invalid());
        }
        for field in token["fields"].as_array().ok_or_else(invalid)? {
            let name = field["name"].as_str().ok_or_else(invalid)?;
            if !names.insert(name) {
                return Err(invalid());
            }
            let item = &field["value"];
            metadata(item, 0)?;
            match name {
                "orig_content" if item["kind"] == "null" => (),
                "content" | "orig_content" | "type" => {
                    if item["kind"] != "bytes" {
                        return Err(invalid());
                    }
                    let data = bytes(item["hex"].as_str().ok_or_else(invalid)?)?;
                    match name {
                        "content" => content = Some(data),
                        "orig_content" => original = Some(data),
                        _ => {
                            types.insert(String::from_utf8(data).map_err(|_| invalid())?);
                        }
                    }
                }
                "line" | "column" | "length" if mapped => {
                    let n = item["value"].as_i64().ok_or_else(invalid)?;
                    if item["kind"] != "int" || n < 0 || (name != "length" && n == 0) {
                        return Err(invalid());
                    }
                }
                _ => (),
            }
        }
        if !["code", "type", "content"]
            .iter()
            .all(|name| names.contains(name))
            || (mapped
                && !["line", "column", "length"]
                    .iter()
                    .all(|name| names.contains(name)))
        {
            return Err(invalid());
        }
        raw.extend(original.or(content).ok_or_else(invalid)?);
        if raw.len() > 1024 * 1024 || token["raw_end"].as_u64() != Some(raw.len() as u64) {
            return Err(invalid());
        }
    }
    if bytes(value["reconstruction_hex"].as_str().ok_or_else(invalid)?)? != raw
        || value["reconstructs_source"].as_bool() != Some(raw == source)
    {
        return Err(invalid());
    }
    Ok((tokens.len(), types))
}

/// Capture actual lexical/full PHPCS tokenizer APIs; never report native parity.
///
/// # Errors
/// Returns explicit blockers for unavailable native comparison, non-Linux oracle
/// environments, pin drift, failed processes or malformed/unexpected observations.
/// Only ignored artifacts are written; native commands never invoke PHP.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Oracle)
}

/// Compare every lexical and mapped token field in the explicit flat-source suite.
///
/// Auxiliary state and general mapping contexts are outside this focused gate.
/// # Errors
/// Returns oracle, native adapter, integrity or exact token-field mismatch errors.
pub fn run_flat(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Flat)
}

/// Compare complete lexical/mapped fields for bounded named functions and calls.
/// # Errors
/// Returns the pin, capture and exact field comparison errors of the flat suite.
/// Auxiliary tokenizer state and other mapping contexts remain outside this gate.
pub fn run_functions(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Functions)
}

/// Compare lexical/mapped namespace and ungrouped import fields with pinned PHP.
///
/// # Errors
/// Returns pin, capture, native admission or exact ordered field mismatch errors.
/// Auxiliary tokenizer state and general PHP grammar remain outside this gate.
pub fn run_namespaces(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Namespaces)
}

/// Compare closed annotation-free docblock pieces and complete ordered token fields.
///
/// # Errors
/// Returns pin, capture, native admission or exact field mismatch errors.
/// Unclosed comments, annotations and auxiliary tokenizer state remain unsupported.
pub fn run_docblocks(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Docblocks)
}

/// Compare PHPCS class/trait token adaptation and bounded nested scope fields.
///
/// # Errors
/// Returns pin, capture, admission or exact ordered field mismatch errors.
/// Mago still performs raw lexing; general class members and auxiliary state remain open.
pub fn run_classes(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Classes)
}

/// Compare PHPCS array identities and delimiter maps over unchanged Mago lexing.
///
/// # Errors
/// Returns pin, capture, admission or exact lexical/mapped field mismatch errors.
/// Destructuring, member/signature syntax and auxiliary state remain outside this gate.
pub fn run_arrays(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Arrays)
}

/// Compare admitted PHPCS member declaration fields over unchanged Mago lexing.
/// # Errors
/// Returns pin, capture, admission or exact field mismatches; compound types,
/// hooks/promotion and complete member/signature acceptance remain outside this gate.
pub fn run_members(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Members)
}

/// Compare ordinary named signatures and nullable marker layouts against PHPCS.
/// # Errors
/// Returns pin/capture/admission or exact field mismatch errors. Compound, reference,
/// variadic, promoted and anonymous signatures remain outside this bounded gate.
pub fn run_signatures(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Signatures)
}

/// Compare braced conditional scope/owner maps and admitted predicate identities.
/// # Errors
/// Returns pin/capture/admission or exact field mismatches; unbraced and alternate
/// syntax, separate else-if spelling and other control structures remain open.
pub fn run_conditionals(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Conditionals)
}

/// Compare admitted arithmetic/coalescing and ordinary static access with PHPCS.
/// # Errors
/// Returns pin/capture/admission or exact field mismatch errors; dynamic member
/// braces, contextual keyword names and full expression/default grammar remain open.
pub fn run_expressions(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Expressions)
}

/// Compare named construction and throw fields without executing source or constructors.
/// Anonymous/dynamic constructors and broader declaration defaults remain unsupported.
/// # Errors
/// Returns pin/capture/admission errors or exact token field mismatches.
pub fn run_construction(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Construction)
}

/// Compare current and legacy PHP cast fields without executing cast expressions.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. Mago-only cast
/// whitespace, binary string prefixes and broader defaults remain unsupported.
pub fn run_casts(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Casts)
}

/// Compare global/loading/path token fields without reading included files or constants.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. Dynamic globals,
/// contextual keyword names and broader defaults remain explicit gaps.
pub fn run_loading(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Loading)
}

/// Compare ordinary operators and expression references without evaluating operands.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. Compound/ref
/// signatures, pipe expressions and operator defaults remain explicit gaps.
pub fn run_operators(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Operators)
}

/// Compare braced foreach owners/scopes and body control tokens without iterating.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. Unbraced/alternate
/// iteration and destructured/dynamic targets remain explicit gaps.
pub fn run_iteration(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Iteration)
}

/// Compare empty/isset/unset identities and owners without evaluating operands.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. Empty argument
/// lists, unported contextual names/defaults and other constructs remain gaps.
pub fn run_constructs(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Constructs)
}

/// Compare flat compound and admitted contextual type fields without resolving names.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. DNF, mixed/nullable
/// compounds and reference/variadic declarations remain explicit gaps.
pub fn run_types(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Types)
}

/// Compare ordinary closure identities/scopes and condition codes without execution.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. Captures,
/// reference signatures, arrow functions and anonymous classes remain gaps.
pub fn run_closures(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Closures)
}

/// Compare variadic/unpacking/first-class-callable token fields without execution.
/// # Errors
/// Returns pin/capture/admission errors or exact field mismatches. Reference
/// signatures, variadic defaults/non-final parameters and broader defaults remain gaps.
pub fn run_ellipsis(root: &Path, oracle_only: bool) -> Result<()> {
    run_inner(root, oracle_only, Profile::Ellipsis)
}

/// Select a reviewed fixture scope without changing the shared capture contract.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Profile {
    Oracle,
    Flat,
    Functions,
    Namespaces,
    Docblocks,
    Classes,
    Arrays,
    Members,
    Signatures,
    Conditionals,
    Expressions,
    Construction,
    Casts,
    Loading,
    Operators,
    Iteration,
    Constructs,
    Types,
    Closures,
    Ellipsis,
}

/// Capture shared pinned APIs and optionally compare every supported token field.
fn run_inner(root: &Path, oracle_only: bool, profile: Profile) -> Result<()> {
    let ellipsis = profile == Profile::Ellipsis;
    let closures = profile == Profile::Closures;
    let types = profile == Profile::Types;
    let constructs = profile == Profile::Constructs;
    let iteration = profile == Profile::Iteration;
    let operators = profile == Profile::Operators;
    let loading = profile == Profile::Loading;
    let casts = profile == Profile::Casts;
    let construction = profile == Profile::Construction;
    let expressions = profile == Profile::Expressions;
    let conditionals = profile == Profile::Conditionals;
    let signatures = profile == Profile::Signatures;
    let members = profile == Profile::Members;
    let arrays = profile == Profile::Arrays;
    let classes = profile == Profile::Classes;
    let docblocks = profile == Profile::Docblocks;
    let functions = profile == Profile::Functions;
    let flat = profile == Profile::Flat;
    let namespaces = profile == Profile::Namespaces;
    let compare = profile != Profile::Oracle;
    if !oracle_only && !compare {
        return Err(Error::Blocked("native tokenizer comparison is not implemented; use --oracle-only for the pinned baseline".into()));
    }
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "tokenizer oracle currently requires Linux Docker".into(),
        ));
    }
    let suite_bytes = fs::read(root.join(if ellipsis {
        "fixtures/tokenizer/ellipsis-cases.json"
    } else if closures {
        "fixtures/tokenizer/closure-cases.json"
    } else if types {
        "fixtures/tokenizer/type-cases.json"
    } else if constructs {
        "fixtures/tokenizer/construct-cases.json"
    } else if iteration {
        "fixtures/tokenizer/iteration-cases.json"
    } else if operators {
        "fixtures/tokenizer/operator-cases.json"
    } else if loading {
        "fixtures/tokenizer/loading-cases.json"
    } else if casts {
        "fixtures/tokenizer/cast-cases.json"
    } else if construction {
        "fixtures/tokenizer/construction-cases.json"
    } else if expressions {
        "fixtures/tokenizer/expression-cases.json"
    } else if conditionals {
        "fixtures/tokenizer/conditional-cases.json"
    } else if signatures {
        "fixtures/tokenizer/signature-cases.json"
    } else if members {
        "fixtures/tokenizer/member-cases.json"
    } else if arrays {
        "fixtures/tokenizer/array-cases.json"
    } else if classes {
        "fixtures/tokenizer/class-cases.json"
    } else if docblocks {
        "fixtures/tokenizer/docblock-cases.json"
    } else if namespaces {
        "fixtures/tokenizer/namespace-cases.json"
    } else if functions {
        "fixtures/tokenizer/function-cases.json"
    } else if flat {
        "fixtures/tokenizer/flat-cases.json"
    } else {
        "fixtures/tokenizer/cases.json"
    }))?;
    let suite: Suite = serde_json::from_slice(&suite_bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    validate(
        &suite,
        lock["upstream"]["commit"]
            .as_str()
            .ok_or_else(|| Error::Invalid("missing pin".into()))?,
    )?;
    oracle::verify(root)?;
    for case in &suite.cases {
        match (&case.upstream_source, &case.upstream_sha256) {
            (None, None) => (),
            (Some(path), Some(digest))
                if matches!(
                    path.as_str(),
                    "src/Standards/Generic/Tests/Files/LineEndingsUnitTest.1.inc"
                        | "tests/Core/Tokenizers/Comment/SingleLineDocBlockTest.inc"
                ) =>
            {
                let original = fs::read(root.join(".upstream/PHP_CodeSniffer").join(path))?;
                if original != bytes(&case.source_hex)?
                    || *digest != format!("{:x}", Sha256::digest(&original))
                {
                    return Err(Error::Invalid(
                        "imported tokenizer fixture bytes or digest drift".into(),
                    ));
                }
            }
            _ => {
                return Err(Error::Invalid(
                    "unreviewed imported tokenizer fixture".into(),
                ));
            }
        }
    }
    let directory = oracle::artifacts(
        root,
        if ellipsis {
            "tokenizer-ellipsis"
        } else if closures {
            "tokenizer-closures"
        } else if types {
            "tokenizer-types"
        } else if constructs {
            "tokenizer-constructs"
        } else if iteration {
            "tokenizer-iteration"
        } else if operators {
            "tokenizer-operators"
        } else if loading {
            "tokenizer-loading"
        } else if casts {
            "tokenizer-casts"
        } else if construction {
            "tokenizer-construction"
        } else if expressions {
            "tokenizer-expressions"
        } else if conditionals {
            "tokenizer-conditionals"
        } else if signatures {
            "tokenizer-signatures"
        } else if members {
            "tokenizer-members"
        } else if arrays {
            "tokenizer-arrays"
        } else if classes {
            "tokenizer-classes"
        } else if docblocks {
            "tokenizer-docblocks"
        } else if namespaces {
            "tokenizer-namespaces"
        } else if functions {
            "tokenizer-functions"
        } else if flat {
            "tokenizer-flat"
        } else {
            "tokenizer-oracle"
        },
    )?;
    let input = directory.join("inputs.json");
    fs::write(&input, serde_json::to_vec_pretty(&suite.cases.iter().map(|case| json!({
        "id":case.id,"source_hex":case.source_hex,"eol_hex":case.eol_hex,"tab_width":case.tab_width
    })).collect::<Vec<_>>())?)?;
    fs::write(directory.join("suite.json"), &suite_bytes)?;
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "scope":suite.scope,"upstream_lock":lock,"oracle_only":oracle_only,
            "suite_sha256":format!("{:x}",Sha256::digest(&suite_bytes)),
            "input_sha256":format!("{:x}",Sha256::digest(fs::read(&input)?)),
            "adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/tokenizer.php"))?)),
            "xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?))
        }))?,
    )?;
    let mut receipts = Vec::new();
    let mut mismatches = Vec::new();
    for mode in ["phpcs", "phpcbf"] {
        let capture_path = directory.join(mode);
        let capture = oracle::tokenizer(root, &input, mode, &capture_path)?;
        if capture.exit_code != Some(0)
            || capture.timed_out
            || !fs::read(capture_path.join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "tokenizer oracle failed; artifacts: {}",
                directory.display()
            )));
        }
        let output: Value = serde_json::from_slice(&fs::read(capture_path.join("stdout.bin"))?)?;
        if compare && output["short_open_tag"] != "1" {
            return Err(Error::Blocked(
                "flat native tokenizer expects the observed oracle short_open_tag=1".into(),
            ));
        }
        let observations = output["observations"]
            .as_array()
            .ok_or_else(|| Error::Blocked("missing tokenizer observations".into()))?;
        if observations.len() != suite.cases.len() {
            return Err(Error::Blocked("tokenizer observation count differs".into()));
        }
        for (case, observed) in suite.cases.iter().zip(observations) {
            let source = bytes(&case.source_hex)?;
            let outcome = &observed["outcome"];
            if observed["id"] != case.id
                || bytes(observed["source_hex"].as_str().unwrap_or("invalid"))? != source
                || outcome["status"] != case.expected_status
            {
                return Err(Error::Blocked(format!(
                    "unexpected tokenizer outcome for {}",
                    case.id
                )));
            }
            let counts = if case.expected_status == "tokens" {
                let lexical = stage(&outcome["lexical"], &source, false)?;
                let mapped = stage(&outcome["mapped"], &source, true)?;
                metadata(&outcome["auxiliary"], 0)?;
                if !case
                    .expected_types
                    .iter()
                    .all(|name| mapped.1.contains(name))
                {
                    return Err(Error::Blocked(format!(
                        "expected token type missing for {}",
                        case.id
                    )));
                }
                json!({"lexical_tokens":lexical.0,"mapped_tokens":mapped.0,"types":mapped.1,
                    "lexical_reconstructs_source":outcome["lexical"]["reconstructs_source"],
                    "mapped_reconstructs_source":outcome["mapped"]["reconstructs_source"]})
            } else {
                if outcome["class"] != "PHP_CodeSniffer\\Exceptions\\TokenizerException" {
                    return Err(Error::Blocked(
                        "unexpected tokenizer exception class".into(),
                    ));
                }
                bytes(outcome["message_hex"].as_str().unwrap_or("invalid"))?;
                json!({"tokenizer_error":outcome["class"]})
            };
            if compare && !oracle_only {
                let native =
                    native_stages(&source, &bytes(&case.eol_hex)?, case.tab_width as usize)
                        .map_err(|error| {
                            Error::Blocked(format!(
                                "{}/{mode}: {error}; artifacts: {}",
                                case.id,
                                directory.display()
                            ))
                        })?;
                fs::write(
                    capture_path.join(format!("{}-native.json", case.id)),
                    serde_json::to_vec_pretty(&native)?,
                )?;
                if native["lexical"] != outcome["lexical"] || native["mapped"] != outcome["mapped"]
                {
                    mismatches.push(format!("{mode}/{}", case.id));
                }
            }
            receipts.push(json!({"mode":mode,"id":case.id,"status":case.expected_status,"observation":counts}));
        }
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(&json!({
            "oracle_only":oracle_only,"oracle_cases":receipts.len(),"native_comparisons":if oracle_only {0} else {receipts.len()},
            "scope":suite.scope,"auxiliary_state_compared":false,"failures":mismatches.len(),"mismatches":mismatches,"results":receipts
        }))?,
    )?;
    if !oracle_only {
        println!(
            "{} tokenizer: {} comparisons, {} mismatches; artifacts: {}",
            if ellipsis {
                "PHPCS ellipsis adaptation"
            } else if closures {
                "PHPCS ordinary closure adaptation"
            } else if types {
                "PHPCS flat compound type adaptation"
            } else if constructs {
                "PHPCS empty/isset/unset adaptation"
            } else if iteration {
                "PHPCS braced foreach adaptation"
            } else if operators {
                "PHPCS ordinary operator adaptation"
            } else if loading {
                "PHPCS globals/loading adaptation"
            } else if casts {
                "PHPCS cast adaptation"
            } else if construction {
                "PHPCS construction/throw adaptation"
            } else if expressions {
                "PHPCS expression adaptation"
            } else if conditionals {
                "PHPCS conditional adaptation"
            } else if signatures {
                "PHPCS signature adaptation"
            } else if members {
                "PHPCS member adaptation"
            } else if arrays {
                "PHPCS array adaptation"
            } else if classes {
                "PHPCS class/trait adaptation"
            } else if docblocks {
                "Docblock"
            } else if namespaces {
                "Namespace/import"
            } else if functions {
                "Function/call"
            } else {
                "Flat"
            },
            receipts.len(),
            mismatches.len(),
            directory.display()
        );
        return if mismatches.is_empty() {
            Ok(())
        } else {
            Err(Error::Blocked("token field comparisons failed".into()))
        };
    }
    println!(
        "Tokenizer oracle: {} observations, no native comparisons; artifacts: {}",
        receipts.len(),
        directory.display()
    );
    Ok(())
}

/// Render every supported token field and mapping relationship in PHP key order.
fn native_stages(source: &[u8], eol: &[u8], width: usize) -> Result<Value> {
    use comb_tokenizer::phpcs::{Code, mapped, mapped::Relationship};
    let tokens =
        mapped::tokenize(source, eol, width).map_err(|error| Error::Blocked(error.to_string()))?;
    let binary = |value: &[u8]| json!({"kind":"bytes", "hex":value.iter().map(|b| format!("{b:02x}")).collect::<String>()});
    let integer = |value: usize| json!({"kind":"int", "value":value});
    let stage = |mapped: bool| {
        let reconstructed = tokens
            .iter()
            .flat_map(|mapped_token| {
                let token = &mapped_token.scalar;
                if mapped {
                    token.orig_content.unwrap_or(&token.content)
                } else {
                    &source[token.span.clone()]
                }
            })
            .copied()
            .collect::<Vec<_>>();
        let records = tokens.iter().enumerate().map(|(index, mapped_token)| {
            let token = &mapped_token.scalar;
            let (name, code) = if mapped { (token.name, token.code) } else { mapped_token.lexical_identity.unwrap_or((token.name,token.code)) };
            let code = match code { Code::Native(n) => integer(n as usize), Code::Custom(s) => binary(s.as_bytes()) };
            let mut fields = Vec::new();
            let mut field = |name: &str, value: Value| fields.push(json!({"name":name,"value":value}));
            let content = binary(if mapped { &token.content } else { &source[token.span.clone()] });
            if let Some(comment) = &token.comment {
                field("content", content);
                field("code", code);
                field("type", binary(name.as_bytes()));
                field("comment_opener", integer(comment.opener));
                if let Some(tags) = &comment.tags {
                    field("comment_tags", json!({"kind":"array","entries":tags.iter().enumerate().map(|(index,value)|vec![integer(index),integer(*value)]).collect::<Vec<_>>()}));
                }
                field("comment_closer", integer(comment.closer));
            } else if token.content_first {
                field("content",content);
                field("code",code);
                field("type",binary(name.as_bytes()));
            } else {
                if token.code_first { field("code", code.clone()); }
                field("type", binary(name.as_bytes()));
                if !token.code_first { field("code", code); }
                field("content", content);
            }
            if mapped {
                field("line", integer(token.line));
                field("column", integer(token.column));
                if let Some(original) = token.orig_content { field("orig_content", binary(original)); }
                field("length", integer(token.length));
                for relation in &mapped_token.relationships {
                    let value = match relation {
                        Relationship::ParenthesisCloser(value) => value.map_or_else(||json!({"kind":"null"}), integer),
                        Relationship::NestedParenthesis(value) => json!({"kind":"array","entries":value.iter().map(|(open,close)|vec![integer(*open),integer(*close)]).collect::<Vec<_>>()}),
                        Relationship::ParenthesisOpener(value) | Relationship::ParenthesisOwner(value)
                        | Relationship::BracketOpener(value) | Relationship::BracketCloser(value)
                        | Relationship::ScopeCondition(value) | Relationship::ScopeOpener(value)
                        | Relationship::ScopeCloser(value) => integer(*value),
                    };
                    field(relation.name(), value);
                }
                field("level", integer(mapped_token.level));
                field("conditions", json!({"kind":"array","entries":mapped_token.conditions.iter().map(|(index,code)| {
                    let code=match code { Code::Native(n)=>integer(*n as usize), Code::Custom(s)=>binary(s.as_bytes()) };
                    vec![integer(*index), code]
                }).collect::<Vec<_>>()}));
            }
            json!({"index":index,"raw_start":token.span.start,"raw_end":token.span.end,"fields":fields})
        }).collect::<Vec<_>>();
        json!({"tokens":records,"reconstruction_hex":binary(&reconstructed)["hex"],"reconstructs_source":reconstructed == source})
    };
    Ok(json!({"lexical":stage(false),"mapped":stage(true)}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compact function-map records remain tied to the reviewed fixture bytes and pin.
    #[test]
    fn function_reference_matches_reviewed_input_identity() {
        for (bytes, reference_bytes) in [
            (
                include_bytes!("../../../fixtures/tokenizer/ellipsis-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/ellipsis-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/closure-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/closure-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/type-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/type-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/construct-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/construct-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/iteration-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/iteration-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/operator-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/operator-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/loading-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/loading-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/cast-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/cast-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/construction-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/construction-reference.json")
                    .as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/expression-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/expression-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/conditional-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/conditional-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/signature-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/signature-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/member-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/member-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/array-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/array-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/class-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/class-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/docblock-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/docblock-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/function-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/function-reference.json").as_slice(),
            ),
            (
                include_bytes!("../../../fixtures/tokenizer/namespace-cases.json").as_slice(),
                include_bytes!("../../../fixtures/tokenizer/namespace-reference.json").as_slice(),
            ),
        ] {
            let suite: Suite = serde_json::from_slice(bytes).unwrap();
            let reference: Value = serde_json::from_slice(reference_bytes).unwrap();
            assert_eq!(
                reference["fixture_sha256"],
                format!("{:x}", Sha256::digest(bytes))
            );
            assert_eq!(reference["upstream_commit"], suite.upstream_commit);
            assert_eq!(
                reference["cases"].as_array().unwrap().len(),
                suite.cases.len()
            );
            for (case, record) in suite
                .cases
                .iter()
                .zip(reference["cases"].as_array().unwrap())
            {
                assert_eq!(record["id"], case.id);
            }
        }
    }

    /// Unsafe identities, bytes and bounds must fail before any oracle process.
    #[test]
    fn malformed_tokenizer_fixtures_are_rejected() {
        let input = include_bytes!("../../../fixtures/tokenizer/cases.json");
        let mut suite: Suite = serde_json::from_slice(input).unwrap();
        let pin = suite.upstream_commit.clone();
        validate(&suite, &pin).unwrap();
        suite.cases[0].source_hex = "0g".into();
        assert!(validate(&suite, &pin).is_err());
        suite.cases[0].source_hex.clear();
        suite.cases[0].tab_width = 255;
        assert!(validate(&suite, &pin).is_err());
        suite.cases[0].tab_width = 0;
        suite.cases[1].id = suite.cases[0].id.clone();
        assert!(validate(&suite, &pin).is_err());
        assert!(bytes("0").is_err());
        assert_eq!(bytes("00ff").unwrap(), [0, 255]);
    }

    /// Null, booleans, integers, bytes and ordered key types cannot collapse.
    #[test]
    fn metadata_preserves_types_and_rejects_unreviewed_objects() {
        for value in [
            json!({"kind":"null"}),
            json!({"kind":"bool","value":false}),
            json!({"kind":"int","value":0}),
            json!({"kind":"bytes","hex":"00ff"}),
        ] {
            metadata(&value, 0).unwrap();
        }
        assert!(
            metadata(
                &json!({"kind":"array","entries":[[{"kind":"bool","value":true},{"kind":"null"}]]}),
                0
            )
            .is_err()
        );
        assert!(
            metadata(
                &json!({"kind":"object","class":"Untrusted","value":null}),
                0
            )
            .is_err()
        );
        assert!(metadata(&json!({"kind":"float","value":0.5}), 0).is_err());
        assert!(metadata(&json!({"kind":"bytes","hex":"ff"}), 129).is_err());
    }

    /// A forged source-reconstruction result cannot turn changed bytes into success.
    #[test]
    fn altered_tokenizer_byte_projections_are_rejected() {
        let valid = json!({"tokens":[],"reconstruction_hex":"","reconstructs_source":true});
        stage(&valid, b"", true).unwrap();
        assert!(stage(&valid, b"x", true).is_err());
        let invalid = json!({"tokens":[],"reconstruction_hex":"78","reconstructs_source":false});
        assert!(stage(&invalid, b"x", true).is_err());
    }
}
