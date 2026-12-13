use crate::{Error, Result, oracle};
use comb_config::persistent::Data;
use comb_xtask::process;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
    time::Duration,
};

/// Reviewed CLI transactions, always within disposable package installations.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    upstream_commit: String,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    initial: Option<Vec<(String, String)>>,
    #[serde(default)]
    read_only_config: bool,
    steps: Vec<Vec<String>>,
    expected_codes: Vec<i32>,
    #[serde(default)]
    expected_cbf_codes: Option<Vec<i32>>,
    #[serde(default)]
    input_files: BTreeMap<String, String>,
    #[serde(default)]
    symlinks: BTreeMap<String, String>,
    #[serde(default)]
    installed_catalog: bool,
    #[serde(default)]
    bundled_catalog: bool,
    #[serde(default)]
    missing_standard: bool,
    #[serde(default)]
    xml_error: Option<String>,
    #[serde(default)]
    standard_markers: Vec<String>,
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Exact inert symlink layouts must terminate before analysis or PHP extensions.
/// Targets stay inside each disposable installation; all regular files precede links.
fn safe_symlink_standard(case: &Case) -> bool {
    if !case.installed_catalog
        || case.bundled_catalog
        || case.read_only_config
        || case.initial.is_some()
        || case.xml_error.is_some()
        || case.missing_standard
        || !case.standard_markers.is_empty()
        || case.steps.len() != 1
    {
        return false;
    }
    let args = case.steps[0].iter().map(String::as_str).collect::<Vec<_>>();
    let files = case
        .input_files
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect::<Vec<_>>();
    let links = case
        .symlinks
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect::<Vec<_>>();
    matches!(
        (args.as_slice(), files.as_slice(), links.as_slice()),
        (
            ["--standard=inputs/dangling.xml"],
            [("inputs/placeholder", "")],
            [("inputs/dangling.xml", "missing.xml")]
        ) | (
            ["--standard=inputs/alias.xml"],
            [("inputs/real/target.php", "")],
            [("inputs/alias.xml", "real/target.php")]
        ) | (
            ["--standard=inputs/alias.php"],
            [("inputs/real/target.xml", "not XML")],
            [("inputs/alias.php", "real/target.xml")]
        ) | (
            ["--standard=inputs/alias"],
            [("inputs/real/placeholder", "")],
            [("inputs/alias", "real")]
        ) | (
            ["--standard=inputs/alias"],
            [("inputs/real/ruleset.xml", "not XML")],
            [("inputs/alias", "real")]
        ) | (
            ["--standard=inputs/alias.xml"],
            [("inputs/real/target.xml", "not XML")],
            [("inputs/alias.xml", "real/target.xml")]
        ) | (
            ["--standard=inputs/alias.xml"],
            [("inputs/real/target.xml", "not XML")],
            [
                ("inputs/alias.xml", "second.xml"),
                ("inputs/second.xml", "real/target.xml")
            ]
        ) | (
            ["--standard=inputs/alias"],
            [("inputs/real/ruleset.xml/placeholder", "")],
            [("inputs/alias", "real")]
        ) | (
            ["--standard=inputs/root.xml"],
            [
                ("inputs/real/target.xml", "not XML"),
                (
                    "inputs/root.xml",
                    "<ruleset><rule ref='./alias.xml'/></ruleset>"
                )
            ],
            [("inputs/alias.xml", "real/target.xml")]
        ) | (
            ["--standard=inputs/alias,inputs/dangling.xml"],
            [("inputs/real/ruleset.xml", "not XML")],
            [
                ("inputs/alias", "real"),
                ("inputs/dangling.xml", "missing.xml")
            ]
        ) | (
            ["--standard=inputs/alias.xml", "--version"],
            [("inputs/real/target.xml", "not XML")],
            [("inputs/alias.xml", "real/target.xml")]
        )
    )
}

/// Admit bundled XML only for exact informational requests ending before XML loading.
fn safe_bundled_catalog(case: &Case) -> bool {
    if !case.installed_catalog
        || case.read_only_config
        || case.missing_standard
        || case.xml_error.is_some()
        || !case.input_files.is_empty()
        || case.steps.len() != 1
    {
        return false;
    }
    let args = case.steps[0].iter().map(String::as_str).collect::<Vec<_>>();
    if case.initial.is_none() && case.standard_markers.is_empty() {
        return matches!(args.as_slice(), ["-i"] | ["--standard=psr12", "-i"]);
    }
    case.initial.as_ref().is_some_and(|values| {
        values.as_slice() == [("installed_paths".into(), "./inputs/extra".into())]
    }) && case.standard_markers == ["inputs/extra/Custom/ruleset.xml"]
        && args == ["-i"]
}

/// Admit only guaranteed Runner validation failures before XML or PHP loading.
/// The selected missing name cannot be installed, and a runtime assignment cannot
/// consume the final standard token. Earlier contexts are deliberately restricted.
fn safe_missing_standard(case: &Case) -> bool {
    if safe_nonfile_standard(case) {
        return true;
    }
    if !case.installed_catalog || case.steps.len() != 1 {
        return false;
    }
    let Some((last, prefix)) = case.steps[0].split_last() else {
        return false;
    };
    let selected = matches!(
        last.as_str(),
        "--standard=Missing"
            | "--standard=missing.xml"
            | "--standard=src/Config.php"
            | "--standard=Missing,Other"
            | "--standard=src/Standards/Fixture/ruleset.xml,Missing"
    );
    let prefix = match prefix {
        [] => true,
        [color] => matches!(color.as_str(), "--colors" | "--no-colors"),
        [flag, key, _] => flag == "--runtime-set" && key == "installed_paths",
        _ => false,
    };
    selected
        && prefix
        && case.standard_markers.iter().all(|path| {
            matches!(
                path.as_str(),
                "src/Standards/Fixture/ruleset.xml"
                    | "src/Standards/Zed/ruleset.xml"
                    | "src/Standards/Alpha/ruleset.xml"
                    | "inputs/extra/External/ruleset.xml"
            )
        })
}

/// Admit exact non-file layouts whose selected standard cannot reach XML loading.
/// Empty auxiliary files create directory/file boundaries without extension code.
/// The sole installed marker is intentionally invalid XML, testing validation order.
fn safe_nonfile_standard(case: &Case) -> bool {
    if !case.installed_catalog
        || !case.missing_standard
        || case.bundled_catalog
        || case.read_only_config
        || case.initial.is_some()
        || case.xml_error.is_some()
        || case.steps.len() != 1
        || case.steps[0].len() != 1
        || case.input_files.len() != 1
    {
        return false;
    }
    let Some(target) = case.steps[0][0].strip_prefix("--standard=") else {
        return false;
    };
    let file = match target {
        "inputs/empty" => "inputs/empty/placeholder",
        "inputs/directory.xml" => "inputs/directory.xml/placeholder",
        "inputs/directory.XML.DIST" => "inputs/directory.XML.DIST/placeholder",
        "inputs/nonfile-standard" | "inputs/nonfile-standard/ruleset.xml" => {
            "inputs/nonfile-standard/ruleset.xml/placeholder"
        }
        "inputs/wrong.php" | "inputs/wrong.xml.bak" | "inputs/wrong.XML.DIST.bak" => target,
        "inputs/absent.xml" | "inputs/absent-parent/ruleset.xml" => "inputs/placeholder",
        "inputs/blocker/child.xml" => "inputs/blocker",
        "src/Standards/Fixture/ruleset.xml,inputs/directory.xml" => {
            "inputs/directory.xml/placeholder"
        }
        _ => return false,
    };
    let markers_match = if target.starts_with("src/Standards/") {
        case.standard_markers == ["src/Standards/Fixture/ruleset.xml"]
    } else {
        case.standard_markers.is_empty()
    };
    markers_match && case.input_files.get(file).is_some_and(String::is_empty)
}

/// Reviewed unknown spellings fail before the trailing version terminal.
/// Exact admission cannot turn arbitrary prefixes into executable oracle requests.
const DISPATCH_REJECTIONS: &[&str] = &[
    "--standard",
    "--extensions",
    "--parallel",
    "--severity",
    "--error-severity",
    "--warning-severity",
    "--basepath",
    "--report",
    "--tab-width",
    "--file-list",
    "--stdin-path",
    "--ignore",
    "--exclude",
    "--sniffs",
    "--encoding",
    "--suffix",
    "--generator",
    "--bootstrap",
    "--filter",
    "--help=",
    "--version=",
    "--colors=",
    "--no-colors=",
    "--no-cache=",
    "--ignore-annotations=",
    "--config-set=",
    "--config-delete=",
    "--config-show=",
    "--runtime-set=",
    "---",
    "---version",
];

/// Reviewed malformed tag documents contain no executable directives or references.
/// Exact admission keeps this negative oracle path separate from arbitrary XML.
const TAG_ERRORS: &[&str] = &[
    "<ruleset>",
    "<ruleset><rule>",
    "<ruleset><rule></ruleset>",
    "<ruleset>\n<rule>\n</ruleset>",
    "<ruleset><rule></properties></rule>",
    "<ruleset><rule></properties></ruleset>",
    "<ruleset></rule>",
    "<ruleset/>\n<ruleset/>",
    "<ruleset/>text",
    "<ruleset><rule/></ruleset><rule/>",
    "<ruleset>\r<rule>\r</ruleset>",
    "<ruleset>\r\n<rule>\r\n</ruleset>",
    "<ruleset><description>café</description><rule></ruleset>",
    "<ruleset name=\"café\"><rule></ruleset>",
    "<ruleset><!--x--><rule></ruleset>",
    "<ruleset><![CDATA[text]]><rule></ruleset>",
    "<ruleset><description>text</description>",
    "<ruleset>\n<rule>\n<properties>",
    "<ruleset><rule></rule>",
    "\n <ruleset><rule></ruleset>",
    "﻿<ruleset><rule></ruleset>",
    "<ruleset><description>&amp;&#233;</description><rule></ruleset>",
    "<ruleset name=\"a&amp;b\"><rule></ruleset>",
    "<ruleset/>\r\n junk",
    "<ruleset/><!--ok--><rule/>",
];

/// Reviewed lexical failures contain no executable directives or external entities.
const LEXICAL_ERRORS: &[&str] = &[
    "<ruleset name=\"one\" name=\"two\"/>",
    "<ruleset name=bad/>",
    "<ruleset name \"bad\"/>",
    "<ruleset name=>",
    "<ruleset name=\"bad",
    "<ruleset name=\"a<b\"/>",
    "<ruleset name=\"&missing;\"/>",
    "<ruleset name=\"a&b\"/>",
    "<ruleset><description>&missing;</description></ruleset>",
    "<ruleset><description>a&b</description></ruleset>",
    "<ruleset name=\"&#0;\"/>",
    "<ruleset name=\"&#x110000;\"/>",
    "<ruleset name=\"&#xZZ;\"/>",
    "<ruleset name=\"&#bad;\"/>",
    "<ruleset><description>&broken",
    "<ruleset><description>]]></description></ruleset>",
    "<ruleset><!--open",
    "<ruleset><![CDATA[open",
    "<ruleset",
    "<ruleset><rule",
    "<ruleset></ruleset",
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ruleset><rule></ruleset>",
    "<?xml?><ruleset/>",
    "<?xml encoding=\"UTF-8\" version=\"1.0\"?><ruleset/>",
    "<?xml version=\"1.0\" version=\"1.0\"?><ruleset/>",
    "<ruleset name/>",
    "<ruleset name=\"a\" name=\"b\" name=\"c\"/>",
    "<ruleset name='bad",
    "<ruleset name=\"a<<b\"/>",
    "<ruleset name=\"&#1;\"/>",
    "<ruleset name=\"&#xD800;\"/>",
    "<ruleset><![CDATA[",
    "<ruleset><![CDATA[x",
    "<ruleset><![CDATA[éx",
    "<ruleset><![CDATA[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "<ruleset><description>&#0;</description></ruleset>",
    "<ruleset><description>&#xZZ;</description></ruleset>",
    "<ruleset name=\"&missing;\"><rule></ruleset>",
    "<?xml version=\"1.0\"?><ruleset><rule></ruleset>",
    "<ruleset><description>&missing;</description><rule></ruleset>",
    "<ruleset><description>]]></description><rule></ruleset>",
    "<ruleset name=\"café\" name=\"é\"/>",
    "<ruleset>\n<arg name=\"&missing;\"/>\n</ruleset>",
    "﻿<ruleset name=\"&missing;\"/>",
    "<ruleset><description>]]>x]]></description><rule></ruleset>",
    "<ruleset><description>]]>\n</description><rule></ruleset>",
];

/// Reviewed bound-namespace XML failures cannot reach extension execution.
const QUALIFIED_ERRORS: &[&str] = &[
    "<ruleset xmlns:m=\"urn:m\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:rule></rule></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><rule></m:rule></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:n\"><m:rule></n:arg></ruleset>",
    "<m:ruleset xmlns:m=\"urn:m\"><rule></rule>",
    "<m:ruleset xmlns:m=\"urn:m\"></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"1\" a=\"2\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><rule m:ref=\"1\" m:ref=\"2\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"&missing;\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom>]]></m:custom></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom><unknown></m:custom></ruleset>",
    "<ruleset xmlns:规则=\"urn:m\"><规则:名称></规则:属性></ruleset>",
    "<ruleset xmlns:规则=\"urn:m\">\r\n<规则:名称>\r\n</规则:属性>\r\n</ruleset>",
    "﻿<ruleset xmlns:m=\"urn:m\"><m:rule></m:arg></ruleset>",
    "<ruleset><xml:rule></xml:arg></ruleset>",
    "<ruleset xmlns=\"urn:default\" xmlns:m=\"urn:m\"><m:custom xmlns=\"\"><unknown></m:custom></ruleset>",
    "<ruleset><m:custom xmlns:m=\"urn:m\"></m:other></ruleset>",
    "<ruleset xmlns:m=\"urn:outer\"><m:custom xmlns:m=\"urn:inner\"><m:nested/></m:other></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:rule></n:rule></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom>&missing;</m:custom><rule></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom 属性=\"x\" 属性=\"y\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:me&#x74;adata\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:xml=\"http://www.w3.org/XML/1998/namespace\"><xml:rule></xml:arg></ruleset>",
];

/// Reviewed malformed XML with absolute hierarchical namespace URI metadata.
const URI_ERRORS: &[&str] = &[
    "<ruleset xmlns:m=\"http://example.invalid/schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/schema.xsd\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"HTTPS://EXAMPLE.invalid/schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"http://example.invalid:8080/a/b\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/a%20b?x=1&amp;y=2#part\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/?q=%C3%A9\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/path?x=1#fragment\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/./../schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid./schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://fixture@example.invalid/schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://[::1]:8080/schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://exam%70le.invalid/schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://fixture%40name:sample@example.invalid/schema\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/schema?x=1&amp;y=2\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns=\"https://example.invalid/schema\"><rule></arg></ruleset>",
    "<ruleset xmlns:m=\"urn:outer\"><m:custom xmlns:m=\"https://example.invalid/schema\"><m:nested/></m:other></ruleset>",
    "<ruleset xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:noNamespaceSchemaLocation=\"https://example.invalid/never-fetch.xsd\"><rule></arg></ruleset>",
    "﻿<ruleset xmlns:规则=\"https://example.invalid/schema?q=%C3%A9\">\r\n<规则:名称></规则:属性>\r\n</ruleset>",
];

/// Reviewed malformed attribute cascades with inherited namespace bindings.
const ATTRIBUTE_ERRORS: &[&str] = &[
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom m:a=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom m:a/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a \"x\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom m:a \"x\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"x\"b=\"y\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom m:a=\"x\"m:b=\"y\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"x\" a=\"y\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"x\" b=\"x\" a=\"y\" b=\"y\" c=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"&missing;\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a/>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom m:a=>",
    "<ruleset xmlns:规则=\"urn:m\">\r\n<规则:名称 属性=no/>\r\n</ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/schema\"><m:custom a=no/></ruleset>",
    "<ruleset name=\"x\"namespace=\"y\"/>",
    "<ruleset name=\"x\"name=\"y\"/>",
    "<ruleset name=\"x\" name=\"y\" namespace=no/>",
    "<ruleset name=\"x\" namespace=\"a\" name=\"y\" namespace=\"b\" other=no/>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"x\" a=\"y\" b=\"&#0;\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"x\" a=\"&#0;\"/></ruleset>",
];

/// Reviewed current-tag namespace declarations and incomplete qualified XML.
const SCOPE_ERRORS: &[&str] = &[
    "<m:ruleset xmlns:m=\"urn:m\" name=no/>",
    "<ruleset xmlns:m=\"urn:m\" name=no/>",
    "<ruleset><m:custom xmlns:m=\"urn:m\" a=no/></ruleset>",
    "<ruleset xmlns=\"https://example.invalid/schema\" name=no/>",
    "<规则:ruleset xmlns:规则=\"urn:m\" name=no/>",
    "<ruleset><规则:名称 xmlns:规则=\"urn:m\" 属性=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\"><m:custom",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"unterminated",
    "<ruleset xmlns:m=\"urn:m\"><m:custom m:a=\"unterminated",
    "<ruleset xmlns:m=\"urn:m\"><m:custom></m:custom",
    "<ruleset xmlns:m=\"urn:m\"><m:custom></m:other",
    "<ruleset xmlns:规则=\"urn:m\"><规则:名称 属性=\"unterminated",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"x\" a=\"y\" b=\"unterminated",
    "<m:ruleset xmlns:m=\"urn:m\" name=\"unterminated",
    "<m:ruleset xmlns:m=\"urn:m\"",
    "<m:ruleset xmlns:m=\"https://example.invalid/schema\" name=no/>",
    "<m:ruleset xmlns:m=\"urn:me&#x74;adata\" name=no/>",
    "<ruleset xmlns:m=\"urn:outer\"><m:custom xmlns:m=\"urn:inner\" a=no/></ruleset>",
    "<ruleset xmlns=\"urn:outer\"><m:custom xmlns:m=\"urn:m\" xmlns=\"\" a=no/></ruleset>",
    "<m:ruleset xmlns:m=\"urn:m\" m:a/>",
    "﻿<m:ruleset xmlns:m=\"urn:m\">\r\n<m:custom xmlns:q=\"urn:q\" a=no/>\r\n</m:ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/schema\"><m:custom a=\"unterminated",
    "<ruleset name=\"x\"",
    "<ruleset name=\"x\" name=\"y\"",
    "<ruleset xmlns:m=\"urn:m\"><m:custom a=\"x\"",
];

/// Reviewed expanded-attribute warnings accompanied by fatal XML syntax errors.
const EXPANDED_ERRORS: &[&str] = &[
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><rule m:a=\"1\" n:a=\"2\"></arg></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom a=\"1\" a=\"2\" m:b=\"1\" n:b=\"2\" c=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:b=\"1\" n:b=\"2\" a=\"1\" a=\"2\" c=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" a=\"&missing;\"/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\">]]></m:custom></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\">",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\"",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" b=\"unterminated",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:a=\"1\" n:a=\"2\"><rule></arg></ruleset>",
    "<ruleset><m:custom xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:other\"><m:custom xmlns:n=\"urn:m\" m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom a=\"0\" m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" xmlns:p=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" p:a=\"3\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" m:a=\"3\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" n:a=\"3\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" m:a=\"2\" n:a=\"3\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\">\r\n<m:custom m:属性=\"1\" n:属性=\"2\" b=no/>\r\n</ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:&#109;\"><m:custom m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/ns?x=1&amp;y=2\" xmlns:n=\"https://example.invalid/ns?x=1&amp;y=2\"><m:custom m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:other\"><m:custom m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"https://example.invalid/name\" xmlns:n=\"https://example.invalid/%6eame\"><m:custom m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" xmlns:p=\"urn:m\"><m:custom m:a=\"0\" m:a=\"1\" n:a=\"2\" n:a=\"3\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" xmlns:p=\"urn:m\"><m:custom m:a=\"0\" n:a=\"1\" n:a=\"2\" p:a=\"3\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" xmlns:p=\"urn:m\"><m:custom m:a=\"0\" n:a=\"1\" m:a=\"2\" n:a=\"3\" b=no/></ruleset>",
    "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" xmlns:p=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" n:a=\"3\" b=\"1\" b=\"2\" c=no/></ruleset>",
];

/// Reviewed relative namespace bindings, each followed by a fatal XML failure.
const RELATIVE_URI_ERRORS: &[&str] = &[
    "<ruleset xmlns=\"relative\"><rule></arg></ruleset>",
    "<ruleset xmlns=\"../rules\"><rule></arg></ruleset>",
    "<ruleset xmlns=\"/rules/schema\"><rule></arg></ruleset>",
    "<ruleset xmlns=\"#local\"><rule></arg></ruleset>",
    "<ruleset xmlns=\"relative?x=1&amp;y=2\"><rule></arg></ruleset>",
    "<ruleset xmlns=\"rel%20ative\"><rule></arg></ruleset>",
    "<ruleset xmlns=\"//example.invalid/path\"><rule></arg></ruleset>",
    "<ruleset xmlns:m=\"relative\"><m:rule></m:arg></ruleset>",
    "<ruleset xmlns:m=\"relative\" xmlns:n=\"relative\"><rule m:a=\"1\" n:a=\"2\"></arg></ruleset>",
    "<ruleset xmlns=\"relative\" name=no>",
    "<ruleset name=no xmlns=\"relative\">",
    "<ruleset xmlns=\"relative\"><rule xmlns=\"child\"></arg></ruleset>",
    "<ruleset xmlns=\"relative\"><rule xmlns=\"\"></arg></ruleset>",
    "<ruleset xmlns=\"relative\"><rule>",
    "<ruleset xmlns=\"relative\"",
    "﻿<ruleset name=\"café\"\r\n xmlns=\"../rules\">\r\n<rule></arg></ruleset>",
    "<ruleset xmlns=\"relative\" name=\"&missing;\"><rule></arg></ruleset>",
    "<ruleset name=\"&missing;\" xmlns=\"relative\"><rule></arg></ruleset>",
    "<ruleset xmlns=\"relative\"name=\"x\"/>",
    "<ruleset xmlns=\"relative\"><rule><properties></arg></rule></ruleset>",
];

/// Exact local XML chains whose final file fails before extension registration.
const INCLUDED_XML_ERRORS: &[(&str, &[(&str, &str)])] = &[
    (
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:parent=\"1\" n:parent=\"2\"><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[("inputs/child.xml", "<ruleset><rule></arg></ruleset>")],
    ),
    (
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:parent=\"1\" n:parent=\"2\"><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[(
            "inputs/child.xml",
            "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><rule m:current=\"1\" n:current=\"2\"></arg></ruleset>",
        )],
    ),
    (
        "<ruleset><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[
            (
                "inputs/child.xml",
                "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:child=\"1\" n:child=\"2\"><rule ref=\"./grandchild.xml\"/></ruleset>",
            ),
            ("inputs/grandchild.xml", "<ruleset><rule></arg></ruleset>"),
        ],
    ),
    (
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:parent=\"1\" n:parent=\"2\"><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[
            (
                "inputs/child.xml",
                "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:child=\"1\" n:child=\"2\"><rule ref=\"./grandchild.xml\"/></ruleset>",
            ),
            ("inputs/grandchild.xml", "<ruleset><rule></arg></ruleset>"),
        ],
    ),
    (
        "<ruleset><rule ref=\"./inputs/first.xml\"/><rule ref=\"./inputs/second.xml\"/></ruleset>",
        &[
            (
                "inputs/first.xml",
                "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:prior=\"1\" n:prior=\"2\"/></ruleset>",
            ),
            ("inputs/second.xml", "<ruleset><rule></arg></ruleset>"),
        ],
    ),
    (
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:parent=\"1\" n:parent=\"2\"><rule ref=\"./inputs/first.xml\"/><rule ref=\"./inputs/first.xml\"/><rule ref=\"./inputs/second.xml\"/></ruleset>",
        &[
            (
                "inputs/first.xml",
                "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:prior=\"1\" n:prior=\"2\"/></ruleset>",
            ),
            ("inputs/second.xml", "<ruleset><rule></arg></ruleset>"),
        ],
    ),
    (
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:parent=\"1\" n:parent=\"2\"><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[(
            "inputs/child.xml",
            "<ruleset xmlns:规则=\"urn:m\"><规则:名称></规则:属性></ruleset>",
        )],
    ),
    (
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\" m:parent=\"1\" n:parent=\"2\"><rule ref=\"./inputs/café.xml\"/></ruleset>",
        &[("inputs/café.xml", "not XML")],
    ),
];

/// Exact data-only rulesets that fail through missing references or later fatal input.
const MISSING_REFERENCE_ERRORS: &[(&str, &[(&str, &str)])] = &[
    ("<ruleset><rule ref=\"Missing.One.Sniff\"/></ruleset>", &[]),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"/><rule ref=\"Missing.Two.Sniff\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"/><rule ref=\"Missing.One.Sniff\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"./missing.xml\"/><rule ref=\"missing.xml\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.Before.Sniff\"/><rule ref=\"./inputs/child.xml\"/><rule ref=\"Missing.After.Sniff\"/></ruleset>",
        &[(
            "inputs/child.xml",
            "<ruleset><rule ref=\"Missing.Child.Sniff\"/></ruleset>",
        )],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><exclude name=\"Missing.Excluded.Sniff\"/></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.Check.Sniff\" phpcs-only=\"true\"/><rule ref=\"Missing.Fix.Sniff\" phpcbf-only=\"true\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.Before.Sniff\"/><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[("inputs/child.xml", "<ruleset><rule></arg></ruleset>")],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"/><file>missing.php</file></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"./inputs/child.xml\"/><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[(
            "inputs/child.xml",
            "<ruleset><rule ref=\"Missing.Child.Sniff\"/></ruleset>",
        )],
    ),
    (
        "<ruleset><rule ref=\"\"/><rule ref=\"Missing.One.Sniff\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.属性.名称\"/><rule ref=\"Missing.Other.Sniff\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One&#46;Sniff\"/><rule ref=\"Missing.Two.Sniff\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"/><arg name=\"parallel\" value=\"bad\"/></ruleset>",
        &[],
    ),
];

/// Exact four-class pre-registration cache failures, with no executable sniff paths.
const CACHED_CONFIGURATION_ERRORS: &[(&str, &[(&str, &str)])] = &[
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type>invalid</type></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><properties><property name=\"a\" type=\"array\" value=\"one,two\"/></properties></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><properties><property name=\"a\" type=\"array\" value=\"one,two\"/><property name=\"b\" type=\"array\" value=\"three,four\"/></properties><type>INVALID</type></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type>first</type></rule><rule ref=\"Missing.Two.Sniff\"><type>second</type></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><properties><property name=\"a\" type=\"array\" value=\"one,two\"/><property name=\"b\" type=\"array\" value=\"three,four\"/></properties></rule></ruleset>",
        &[],
    ),
    ("<ruleset><rule ref=\"Internal\"/></ruleset>", &[]),
    (
        "<ruleset><rule ref=\"iNtErNaL\"/><rule ref=\"Missing.One.Sniff\"/></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><exclude name=\"Internal\"/></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Internal.NoCodeFound\"><type>invalid</type></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type phpcs-only=\"true\">invalid</type><properties phpcbf-only=\"true\"><property name=\"a\" type=\"array\" value=\"one,two\"/><property name=\"b\" type=\"array\" value=\"three,four\"/></properties></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type>invalid</type></rule><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[("inputs/child.xml", "<ruleset><rule></arg></ruleset>")],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type>invalid</type></rule><file>missing.php</file></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.Parent.Sniff\"><type>parent</type></rule><rule ref=\"./inputs/child.xml\"/></ruleset>",
        &[(
            "inputs/child.xml",
            "<ruleset><rule ref=\"Missing.Child.Sniff\"><properties><property name=\"a\" type=\"array\" value=\"one,two\"/></properties></rule></ruleset>",
        )],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type> WaRnInG </type></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type>warning</type><properties><property name=\"a\" type=\"array\" value=\"one,two\"/></properties></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><type phpcs-only=\"false\">invalid</type><properties phpcbf-only=\"false\"><property name=\"a\" type=\"array\" value=\"one,two\"/></properties></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><properties><property name=\"\" type=\"array\" value=\"\"/></properties></rule></ruleset>",
        &[],
    ),
    (
        "<ruleset><rule ref=\"Missing.One.Sniff\"><properties><property name=\"a\" type=\"array\" value=\"one,two\"/><property name=\"a\" type=\"array\" value=\"one,two\"/></properties></rule></ruleset>",
        &[],
    ),
];

/// Require the isolated catalog and fixed single XML-selection command.
fn xml_error_context(case: &Case) -> bool {
    case.installed_catalog
        && !case.bundled_catalog
        && case.standard_markers.is_empty()
        && case.initial.is_none()
        && !case.missing_standard
        && case.steps == [vec!["--standard=broken.xml".to_owned()]]
}

/// Admit exact local failure chains, never arbitrary XML, PHP or extra files.
/// Literals guarantee malformed XML, missing local inputs or zero-sniff reference
/// failures in the isolated empty installation; no extension or analysis can run.
fn safe_local_ruleset_error(case: &Case) -> bool {
    xml_error_context(case)
        && case.xml_error.as_ref().is_some_and(|root| {
            INCLUDED_XML_ERRORS
                .iter()
                .chain(MISSING_REFERENCE_ERRORS)
                .chain(CACHED_CONFIGURATION_ERRORS)
                .any(|(source, files)| {
                    root == source
                        && case.input_files.len() == files.len()
                        && files.iter().all(|(path, contents)| {
                            case.input_files
                                .get(*path)
                                .is_some_and(|value| value == contents)
                        })
                })
        })
}

/// Admit exact malformed documents or reviewed local chains ending in failure.
/// Valid standalone XML, extra inputs and other execution contexts stay excluded.
fn safe_xml_error(case: &Case) -> bool {
    safe_local_ruleset_error(case)
        || (xml_error_context(case)
            && case.input_files.is_empty()
            && case.xml_error.as_ref().is_some_and(|source| {
                (!source.contains('<')
                    || TAG_ERRORS.contains(&source.as_str())
                    || LEXICAL_ERRORS.contains(&source.as_str())
                    || QUALIFIED_ERRORS.contains(&source.as_str())
                    || URI_ERRORS.contains(&source.as_str())
                    || ATTRIBUTE_ERRORS.contains(&source.as_str())
                    || SCOPE_ERRORS.contains(&source.as_str())
                    || EXPANDED_ERRORS.contains(&source.as_str())
                    || RELATIVE_URI_ERRORS.contains(&source.as_str()))
                    && source.len() <= 4096
            }))
}

/// Compare actual binaries and exact output/status/files with isolated pinned Config.
///
/// # Errors
/// Rejects unsafe fixtures, pin drift, unexpected source changes and mismatches.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "config command parity requires Linux Docker".into(),
        ));
    }
    let bytes = fs::read(root.join("fixtures/config-commands/cases.json"))?;
    let suite: Suite = serde_json::from_slice(&bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if suite.cases.iter().any(|case| case.bundled_catalog) {
        crate::dev_catalog::validate(root)?;
    }
    if suite.upstream_commit != lock["upstream"]["commit"] || suite.cases.is_empty() {
        return Err(Error::Invalid("invalid config command suite pin".into()));
    }
    let mut ids = BTreeSet::new();
    for c in &suite.cases {
        if !c.symlinks.is_empty() && !safe_symlink_standard(c) {
            return Err(Error::Invalid("unsafe symlink command fixture".into()));
        }
        if c.id.is_empty()
            || !c.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            || !ids.insert(&c.id)
            || c.steps.is_empty()
            || c.expected_codes.len() != c.steps.len()
            || c.expected_cbf_codes
                .as_ref()
                .is_some_and(|v| v.len() != c.steps.len())
            || c.steps
                .iter()
                .any(|s| s.is_empty() || s.iter().any(|s| s.contains('\0')))
        {
            return Err(Error::Invalid("invalid config command fixture".into()));
        }
        if c.bundled_catalog && !safe_bundled_catalog(c) {
            return Err(Error::Invalid("unsafe bundled catalog command".into()));
        }
        if c.read_only_config && c.initial.is_none() {
            return Err(Error::Invalid(
                "read-only fixture requires an initial config".into(),
            ));
        }
        if (!c.installed_catalog && !c.standard_markers.is_empty())
            || c.standard_markers.iter().any(|name| {
                !(name.starts_with("src/Standards/") || name.starts_with("inputs/"))
                    || !name.ends_with("/ruleset.xml")
                    || !Path::new(name)
                        .components()
                        .all(|p| matches!(p, std::path::Component::Normal(_)))
            })
        {
            return Err(Error::Invalid("unsafe installed catalog fixture".into()));
        }
        if c.installed_catalog {
            let paths = c
                .initial
                .iter()
                .flatten()
                .filter(|(key, _)| key == "installed_paths")
                .map(|(_, value)| value.as_str())
                .chain(
                    c.steps
                        .iter()
                        .flat_map(|step| step.windows(3))
                        .filter(|v| v[0] == "--runtime-set" && v[1] == "installed_paths")
                        .map(|v| v[2].as_str()),
                );
            for value in paths {
                if value.split(',').any(|p| {
                    let p = p.strip_prefix("./").unwrap_or(p);
                    !p.starts_with("inputs/")
                        || !Path::new(p)
                            .components()
                            .all(|v| matches!(v, std::path::Component::Normal(_)))
                }) {
                    return Err(Error::Invalid("installed catalog leaves fixture".into()));
                }
            }
        }
        for (name, contents) in &c.input_files {
            if !safe_local_ruleset_error(c)
                && !safe_symlink_standard(c)
                && (!name.starts_with("inputs/")
                    || !Path::new(name)
                        .components()
                        .all(|p| matches!(p, std::path::Component::Normal(_)))
                    || contents
                        .lines()
                        .any(|line| !matches!(line, "src/Config.php" | "." | "missing.php" | "")))
            {
                return Err(Error::Invalid("unsafe command input fixture".into()));
            }
        }
        if c.missing_standard && !safe_missing_standard(c) {
            return Err(Error::Invalid(
                "unsafe missing-standard command fixture".into(),
            ));
        }
        if c.xml_error.is_some() && !safe_xml_error(c) {
            return Err(Error::Invalid(
                "unsafe document-start XML error fixture".into(),
            ));
        }
        for step in &c.steps {
            let mut at = 0;
            let mut terminal = false;
            while at < step.len() {
                let arg = &step[at];
                if arg == "--runtime-set" {
                    if at + 2 >= step.len() {
                        terminal = true;
                        break;
                    }
                    at += 3;
                    continue;
                }
                if arg.starts_with('-') && !arg.starts_with("--") && arg.len() > 1 {
                    if arg.as_bytes()[1..].contains(&b'i') && !c.installed_catalog {
                        return Err(Error::Invalid(
                            "installed listing requires an isolated catalog".into(),
                        ));
                    }
                    if !arg[1..].bytes().all(|b| b"psqvnwmlaeh?zi-".contains(&b)) {
                        return Err(Error::Invalid("unsafe short command prefix".into()));
                    }
                    if arg[1..].bytes().any(|b| b"h?zi".contains(&b)) {
                        terminal = true;
                        break;
                    }
                    at += 1;
                    continue;
                }
                if let Some(value) = arg.strip_prefix("--bootstrap=") {
                    if value.split(',').any(|entry| {
                        !matches!(entry, "" | "." | "src/Config.php" | "missing.php")
                            && !c.input_files.contains_key(entry)
                    }) {
                        return Err(Error::Invalid("bootstrap path leaves fixture".into()));
                    }
                    at += 1;
                    continue;
                }
                if let Some(value) = arg.strip_prefix("--file-list=") {
                    if value != "missing.txt" && !c.input_files.contains_key(value) {
                        return Err(Error::Invalid("unsafe command file list".into()));
                    }
                    at += 1;
                    continue;
                }
                if DISPATCH_REJECTIONS.contains(&arg.as_str())
                    || matches!(
                        arg.as_str(),
                        "--config-set"
                            | "--config-delete"
                            | "--config-show"
                            | "--config-show=value"
                            | "--help"
                            | "--version"
                            | "--bogus"
                            | "--encoding"
                            | "--suffix"
                            | "--generator"
                            | "--bootstrap"
                            | "--filter"
                            | "--interactive"
                            | "--explain"
                    )
                {
                    terminal = true;
                    break;
                }
                if arg.starts_with("--report-")
                    && !arg.starts_with("--report-width=")
                    && let Some((_, value)) = arg.split_once('=')
                    && (value.contains([':', '\\'])
                        || Path::new(value).is_absolute()
                        || Path::new(value)
                            .components()
                            .any(|part| matches!(part, std::path::Component::ParentDir)))
                {
                    return Err(Error::Invalid(
                        "report destination leaves command fixture".into(),
                    ));
                }
                if !matches!(
                    arg.as_str(),
                    "" | "--"
                        | "--colors"
                        | "--no-colors"
                        | "--cache"
                        | "--no-cache"
                        | "-"
                        | "."
                        | "src/Config.php"
                        | "missing.php"
                ) && !arg.starts_with("--report-")
                    && !arg.starts_with("--standard=")
                    && ![
                        "--parallel=",
                        "--tab-width=",
                        "--severity=",
                        "--error-severity=",
                        "--warning-severity=",
                        "--extensions=",
                    ]
                    .iter()
                    .any(|prefix| arg.starts_with(prefix))
                    && !arg.starts_with("--report=")
                    && !arg.starts_with("--encoding=")
                    && !arg.starts_with("--generator=")
                    && !arg.starts_with("--filter=")
                    && !arg.starts_with("--sniffs=")
                    && !arg.starts_with("--exclude=")
                    && !arg.starts_with("--ignore=")
                    && !arg.starts_with("--suffix=")
                    && !matches!(
                        arg.as_str(),
                        "--ignore-annotations"
                            | "--ignore-annotations=true"
                            | "--basepath="
                            | "--basepath=missing"
                    )
                {
                    return Err(Error::Invalid("unsafe config command prefix".into()));
                }
                at += 1;
            }
            if !terminal
                && !c.missing_standard
                && c.xml_error.is_none()
                && !safe_symlink_standard(c)
            {
                return Err(Error::Invalid(
                    "fixture must terminate before analysis".into(),
                ));
            }
        }
    }

    oracle::verify(root)?;
    let dir = oracle::artifacts(root, "parity-config-commands")?;
    let workspace = dir.join("oracle-workspace");
    let config_source = fs::read(root.join(".upstream/PHP_CodeSniffer/src/Config.php"))?;
    let standards_source = fs::read(root.join(".upstream/PHP_CodeSniffer/src/Util/Standards.php"))?;
    let bin_parent = std::env::current_exe()?
        .parent()
        .ok_or_else(|| Error::Invalid("missing binary parent".into()))?
        .to_path_buf();
    for tool in ["phpcs", "phpcbf"] {
        for c in &suite.cases {
            for base in [
                workspace.join(tool).join(&c.id),
                dir.join("native").join(tool).join(&c.id),
            ] {
                fs::create_dir_all(base.join("src"))?;
                if !base.starts_with(&workspace) {
                    fs::create_dir_all(base.join("bin"))?;
                }
                fs::write(base.join("src/Config.php"), &config_source)?;
                if c.installed_catalog {
                    fs::create_dir_all(base.join("src/Util"))?;
                    fs::write(base.join("src/Util/Standards.php"), &standards_source)?;
                    if c.bundled_catalog {
                        crate::dev_catalog::materialize(&base, false)?;
                    }
                    for name in &c.standard_markers {
                        let file = base.join(name);
                        fs::create_dir_all(
                            file.parent()
                                .ok_or_else(|| Error::Invalid("missing marker parent".into()))?,
                        )?;
                        fs::write(file, b"INERT_STANDARD_MARKER\n")?;
                    }
                }
                for (name, contents) in &c.input_files {
                    let file = base.join(name);
                    fs::create_dir_all(
                        file.parent()
                            .ok_or_else(|| Error::Invalid("missing input parent".into()))?,
                    )?;
                    fs::write(file, contents)?;
                }
                if !base.starts_with(&workspace) {
                    fs::hard_link(bin_parent.join(tool), base.join("bin").join(tool))?;
                }
                if let Some(source) = &c.xml_error {
                    fs::write(base.join("broken.xml"), source)?;
                }
                if let Some(entries) = &c.initial {
                    let mut data = Data::default();
                    for (k, v) in entries {
                        data.set(k.as_bytes(), Some(v.as_bytes()))
                            .map_err(|e| Error::Invalid(e.to_string()))?;
                    }
                    fs::write(
                        base.join("CodeSniffer.conf"),
                        data.encode().map_err(|e| Error::Invalid(e.to_string()))?,
                    )?;
                }
                if c.read_only_config {
                    let path = base.join("CodeSniffer.conf");
                    let mut permissions = fs::metadata(&path)?.permissions();
                    permissions.set_readonly(true);
                    fs::set_permissions(&path, permissions)?;
                    if fs::OpenOptions::new().write(true).open(&path).is_ok() {
                        return Err(Error::Blocked(
                            "read-only config is writable in this environment".into(),
                        ));
                    }
                }
                if !c.symlinks.is_empty() {
                    #[cfg(unix)]
                    for (name, target) in &c.symlinks {
                        let link = base.join(name);
                        fs::create_dir_all(
                            link.parent()
                                .ok_or_else(|| Error::Invalid("missing symlink parent".into()))?,
                        )?;
                        std::os::unix::fs::symlink(target, link)?;
                    }
                    #[cfg(not(unix))]
                    return Err(Error::Blocked(
                        "symlink command acceptance requires Unix fixtures".into(),
                    ));
                }
            }
        }
    }
    fs::write(dir.join("suite.json"), &bytes)?;
    fs::write(
        dir.join("context.json"),
        serde_json::to_vec_pretty(
            &json!({"upstream_lock":lock,"oracle_only":oracle_only,"filesystem_identity":"Oracle runs with host effective uid/gid; read-only files must reject a non-truncating write-open before comparison","scope":"Actual config command stdout/stderr/status and persistent bytes in disposable installs; package root mapped to @CASE@ only; no analysis or arbitrary PHP config","suite_sha256":format!("{:x}",Sha256::digest(&bytes)),"standards_source_sha256":format!("{:x}",Sha256::digest(&standards_source)),"adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/config-commands.php"))?)),"xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?)),"binary_sha256":{"phpcs":format!("{:x}",Sha256::digest(fs::read(bin_parent.join("phpcs"))?)),"phpcbf":format!("{:x}",Sha256::digest(fs::read(bin_parent.join("phpcbf"))?))}}),
        )?,
    )?;
    let mut results = Vec::new();
    let mut failures = 0;
    let mut count = 0;
    for tool in ["phpcs", "phpcbf"] {
        let capture = oracle::config_commands(root, &workspace, tool, &dir.join(tool))?;
        if capture.exit_code != Some(0)
            || capture.timed_out
            || !fs::read(dir.join(tool).join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "config command oracle failed; artifacts: {}",
                dir.display()
            )));
        }
        let observed: Vec<Value> =
            serde_json::from_slice(&fs::read(dir.join(tool).join("stdout.bin"))?)?;
        let expected_count: usize = suite.cases.iter().map(|c| c.steps.len()).sum();
        if observed.len() != expected_count {
            return Err(Error::Blocked("config command oracle count differs".into()));
        }
        count += observed.len();
        let mut position = 0;
        for c in &suite.cases {
            let base = dir.join("native").join(tool).join(&c.id);
            for (step, args) in c.steps.iter().enumerate() {
                let expected = &observed[position];
                position += 1;
                if expected["id"] != format!("{}/{step}", c.id) {
                    return Err(Error::Blocked("config command identity differs".into()));
                }
                let expected_codes = if tool == "phpcbf" {
                    c.expected_cbf_codes.as_ref().unwrap_or(&c.expected_codes)
                } else {
                    &c.expected_codes
                };
                if expected["code"] != expected_codes[step] {
                    return Err(Error::Blocked(format!(
                        "unexpected oracle exit for {} step {step}; artifacts: {}",
                        c.id,
                        dir.display()
                    )));
                }
                if oracle_only {
                    continue;
                }
                let path = dir
                    .join("captures")
                    .join(tool)
                    .join(&c.id)
                    .join(step.to_string());
                let capture = process::capture(
                    Command::new(base.join("bin").join(tool))
                        .args(args)
                        .current_dir(&base)
                        .env("LC_ALL", "C")
                        .env("LANG", "C")
                        .env("TERM", "dumb"),
                    &path,
                    Duration::from_secs(10),
                )?;
                let normalize = |stream: &str| -> Result<String> {
                    Ok(hex(&fs::read(path.join(stream))?)
                        .replace(&hex(base.as_os_str().as_encoded_bytes()), &hex(b"@CASE@")))
                };
                let file = base.join("CodeSniffer.conf");
                let actual = json!({"id":format!("{}/{step}",c.id),"stdout":normalize("stdout.bin")?,"stderr":normalize("stderr.bin")?,"code":capture.exit_code,"file":if file.is_file(){Some(hex(&fs::read(file)?))}else{None}});
                let mismatch = capture.timed_out || actual != *expected;
                failures += usize::from(mismatch);
                results.push(json!({"id":format!("{tool}/{}/{step}",c.id),"mismatch":mismatch,"actual":actual}));
            }
        }
    }
    for tool in ["phpcs", "phpcbf"] {
        for c in &suite.cases {
            for base in [
                workspace.join(tool).join(&c.id),
                dir.join("native").join(tool).join(&c.id),
            ] {
                if c.read_only_config
                    && !fs::metadata(base.join("CodeSniffer.conf"))?
                        .permissions()
                        .readonly()
                {
                    return Err(Error::Blocked(
                        "read-only config permissions changed".into(),
                    ));
                }
                if fs::read(base.join("src/Config.php"))? != config_source {
                    return Err(Error::Blocked("copied upstream source changed".into()));
                }
                if c.installed_catalog {
                    if fs::read(base.join("src/Util/Standards.php"))? != standards_source {
                        return Err(Error::Blocked("copied Standards source changed".into()));
                    }
                    if c.bundled_catalog {
                        crate::dev_catalog::materialize(&base, true)?;
                    }
                    for name in &c.standard_markers {
                        if fs::read(base.join(name))? != b"INERT_STANDARD_MARKER\n" {
                            return Err(Error::Blocked("installed marker changed".into()));
                        }
                    }
                }
                for (name, contents) in &c.input_files {
                    if fs::read(base.join(name))? != contents.as_bytes() {
                        return Err(Error::Blocked("command input fixture changed".into()));
                    }
                }
                for (name, target) in &c.symlinks {
                    if fs::read_link(base.join(name))? != Path::new(target) {
                        return Err(Error::Blocked("command symlink target changed".into()));
                    }
                }
                if let Some(source) = &c.xml_error
                    && fs::read(base.join("broken.xml"))? != source.as_bytes()
                {
                    return Err(Error::Blocked("XML error fixture changed".into()));
                }
                for entry in fs::read_dir(&base)? {
                    let name = entry?.file_name();
                    if name != "src"
                        && name != "bin"
                        && name != "CodeSniffer.conf"
                        && (name != "broken.xml" || c.xml_error.is_none())
                        && (name != "inputs"
                            || (c.input_files.is_empty()
                                && !c.standard_markers.iter().any(|p| p.starts_with("inputs/"))))
                    {
                        return Err(Error::Blocked(
                            "unexpected config command file mutation".into(),
                        ));
                    }
                }
            }
        }
    }
    fs::write(
        dir.join("summary.json"),
        serde_json::to_vec_pretty(
            &json!({"oracle_only":oracle_only,"oracle_cases":count,"native_comparisons":results.len(),"failures":failures,"results":results}),
        )?,
    )?;
    println!(
        "Config commands: {count} oracle observations, {} native comparisons, {failures} mismatches; artifacts: {}",
        results.len(),
        dir.display()
    );
    if failures != 0 {
        return Err(Error::Blocked("config command mismatches".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Case, safe_bundled_catalog, safe_missing_standard};

    /// Links and all auxiliary bytes are bound to guaranteed inert CLI requests.
    #[test]
    fn symlink_standard_guard_rejects_changed_targets_files_and_execution() {
        let suite: super::Suite = serde_json::from_slice(include_bytes!(
            "../../../fixtures/config-commands/cases.json"
        ))
        .unwrap();
        let cases = suite
            .cases
            .into_iter()
            .filter(|case| !case.symlinks.is_empty())
            .collect::<Vec<_>>();
        assert_eq!(cases.len(), 11);
        for mut case in cases {
            assert!(super::safe_symlink_standard(&case), "{}", case.id);
            let steps = case.steps.clone();
            case.steps[0].push("--bootstrap=src/Config.php".into());
            assert!(!super::safe_symlink_standard(&case));
            case.steps = steps;
            let links = case.symlinks.clone();
            let name = case.symlinks.keys().next().unwrap().clone();
            for target in ["/outside", "../../outside", "src/Config.php"] {
                case.symlinks.insert(name.clone(), target.into());
                assert!(!super::safe_symlink_standard(&case));
            }
            case.symlinks = links;
            case.input_files
                .insert("inputs/run.php".into(), "<?php exit(0);".into());
            assert!(!super::safe_symlink_standard(&case));
            case.input_files.remove("inputs/run.php");
            case.initial = Some(vec![("installed_paths".into(), "./inputs".into())]);
            assert!(!super::safe_symlink_standard(&case));
            case.initial = None;
            case.bundled_catalog = true;
            assert!(!super::safe_symlink_standard(&case));
        }
    }

    /// Non-file fixtures must fail validation before any XML or PHP is loaded.
    #[test]
    fn nonfile_standard_guard_requires_exact_paths_and_inert_files() {
        let suite: super::Suite = serde_json::from_slice(include_bytes!(
            "../../../fixtures/config-commands/cases.json"
        ))
        .unwrap();
        let cases = suite
            .cases
            .into_iter()
            .filter(|case| case.id.starts_with("nonfile-standard-"))
            .collect::<Vec<_>>();
        assert_eq!(cases.len(), 12);
        for mut case in cases {
            assert!(safe_missing_standard(&case), "{}", case.id);
            let original = case.steps.clone();
            case.steps[0].push("--bootstrap=src/Config.php".into());
            assert!(!safe_missing_standard(&case));
            case.steps = original.clone();
            case.steps[0] = vec!["--standard=src/Standards/Fixture/ruleset.xml".into()];
            assert!(!safe_missing_standard(&case));
            case.steps = original;
            let path = case.input_files.keys().next().unwrap().clone();
            case.input_files
                .insert(path.clone(), "<?php exit(0);".into());
            assert!(!safe_missing_standard(&case));
            case.input_files.insert(path, String::new());
            case.input_files
                .insert("inputs/extra.xml".into(), "<ruleset/>".into());
            assert!(!safe_missing_standard(&case));
            case.input_files.remove("inputs/extra.xml");
            case.initial = Some(vec![("installed_paths".into(), "./inputs".into())]);
            assert!(!safe_missing_standard(&case));
        }
    }

    /// Full retained XML is admitted only behind exact non-executing list requests.
    #[test]
    fn bundled_catalog_guard_rejects_execution_and_changed_contexts() {
        let suite: super::Suite = serde_json::from_slice(include_bytes!(
            "../../../fixtures/config-commands/cases.json"
        ))
        .unwrap();
        let cases = suite
            .cases
            .into_iter()
            .filter(|case| case.bundled_catalog)
            .collect::<Vec<_>>();
        assert_eq!(cases.len(), 3);
        for mut case in cases {
            assert!(safe_bundled_catalog(&case));
            case.steps[0].push("--bootstrap=src/Config.php".into());
            assert!(!safe_bundled_catalog(&case));
            case.steps[0].pop();
            case.xml_error = Some("<ruleset/>".into());
            assert!(!safe_bundled_catalog(&case));
            case.xml_error = None;
            case.input_files
                .insert("inputs/run.php".into(), "<?php exit(0);".into());
            assert!(!safe_bundled_catalog(&case));
            case.input_files.clear();
            case.installed_catalog = false;
            assert!(!safe_bundled_catalog(&case));
            case.installed_catalog = true;
            case.initial = Some(vec![("installed_paths".into(), "../outside".into())]);
            assert!(!safe_bundled_catalog(&case));
        }
    }

    /// Invalid fixtures must never let the oracle reach XML or extension execution.
    #[test]
    fn missing_standard_admission_rejects_consumed_or_installed_names() {
        let mut case = Case {
            id: "guard".into(),
            initial: None,
            read_only_config: false,
            steps: vec![vec!["--standard=Missing".into()]],
            expected_codes: vec![16],
            expected_cbf_codes: None,
            input_files: Default::default(),
            symlinks: Default::default(),
            installed_catalog: true,
            bundled_catalog: false,
            missing_standard: true,
            xml_error: None,
            standard_markers: vec![],
        };
        assert!(safe_missing_standard(&case));
        for prefix in [
            vec!["--runtime-set", "key"],
            vec!["--standard=Fixture"],
            vec!["--bootstrap=src/Config.php"],
            vec!["--config-set", "key"],
        ] {
            case.steps[0] = prefix
                .into_iter()
                .map(str::to_owned)
                .chain(std::iter::once("--standard=Missing".into()))
                .collect();
            assert!(!safe_missing_standard(&case));
        }
        case.steps[0] = vec!["--standard=Missing".into()];
        case.standard_markers
            .push("src/Standards/mIsSiNg/ruleset.xml".into());
        assert!(!safe_missing_standard(&case));
        case.standard_markers = vec!["src/Standards/missing.xml/ruleset.xml".into()];
        case.steps[0] = vec!["--standard=missing.xml".into()];
        assert!(!safe_missing_standard(&case));
        case.standard_markers.clear();
        case.steps[0] = vec!["--standard=Fixture".into()];
        assert!(!safe_missing_standard(&case));
        case.steps.clear();
        assert!(!safe_missing_standard(&case));
    }
}

#[cfg(test)]
mod xml_error_tests {
    use super::{
        ATTRIBUTE_ERRORS, Case, EXPANDED_ERRORS, LEXICAL_ERRORS, QUALIFIED_ERRORS,
        RELATIVE_URI_ERRORS, SCOPE_ERRORS, TAG_ERRORS, URI_ERRORS, safe_xml_error,
    };

    /// Cached-error fixtures remain exact guaranteed failures without executable paths.
    #[test]
    fn cached_configuration_guard_rejects_changed_roots_inputs_and_contexts() {
        let suite: super::Suite = serde_json::from_slice(include_bytes!(
            "../../../fixtures/config-commands/cases.json"
        ))
        .unwrap();
        let cases = suite
            .cases
            .into_iter()
            .filter(|case| case.id.starts_with("cached-config-"))
            .collect::<Vec<_>>();
        assert_eq!(cases.len(), 18);
        for mut case in cases {
            assert!(safe_xml_error(&case));
            case.steps[0].push("--version".into());
            assert!(!safe_xml_error(&case));
            case.steps[0].pop();
            case.bundled_catalog = true;
            assert!(!safe_xml_error(&case));
            case.bundled_catalog = false;
            case.input_files
                .insert("inputs/run.php".into(), "<?php exit(0);".into());
            assert!(!safe_xml_error(&case));
            case.input_files.remove("inputs/run.php");
            case.xml_error
                .as_mut()
                .unwrap()
                .push_str("<autoload>run.php</autoload>");
            assert!(!safe_xml_error(&case));
        }
    }

    /// Valid XML on this path must remain an exact guaranteed startup failure.
    #[test]
    fn missing_reference_guard_rejects_extra_files_xml_and_execution_context() {
        let suite: super::Suite = serde_json::from_slice(include_bytes!(
            "../../../fixtures/config-commands/cases.json"
        ))
        .unwrap();
        let cases = suite
            .cases
            .into_iter()
            .filter(|case| case.id.starts_with("missing-reference-"))
            .collect::<Vec<_>>();
        assert_eq!(cases.len(), 14);
        for mut case in cases {
            assert!(safe_xml_error(&case));
            case.steps[0].push("--bootstrap=src/Config.php".into());
            assert!(!safe_xml_error(&case));
            case.steps[0].pop();
            case.bundled_catalog = true;
            assert!(!safe_xml_error(&case));
            case.bundled_catalog = false;
            case.input_files
                .insert("inputs/run.php".into(), "<?php exit(0);".into());
            assert!(!safe_xml_error(&case));
            case.input_files.remove("inputs/run.php");
            case.xml_error
                .as_mut()
                .unwrap()
                .push_str("<autoload>run.php</autoload>");
            assert!(!safe_xml_error(&case));
        }
    }

    /// Include fixtures admit exact data-only chains and reject altered sources/context.
    #[test]
    fn warning_isolation_guard_rejects_changed_inputs_and_execution_context() {
        let suite: super::Suite =
            serde_json::from_str(include_str!("../../../fixtures/config-commands/cases.json"))
                .unwrap();
        let cases = suite
            .cases
            .into_iter()
            .filter(|case| case.id.starts_with("xml-isolation-"))
            .collect::<Vec<_>>();
        assert_eq!(cases.len(), 8);
        for mut case in cases {
            assert!(safe_xml_error(&case));
            case.steps[0].push("--version".into());
            assert!(!safe_xml_error(&case));
            case.steps[0].pop();
            case.initial = Some(vec![]);
            assert!(!safe_xml_error(&case));
            case.initial = None;
            case.standard_markers
                .push("src/Standards/Fixture/ruleset.xml".into());
            assert!(!safe_xml_error(&case));
            case.standard_markers.clear();
            let original = case.input_files.clone();
            case.input_files.clear();
            assert!(!safe_xml_error(&case));
            case.input_files = original.clone();
            case.input_files
                .values_mut()
                .next()
                .unwrap()
                .push_str("<autoload>must-not-execute.php</autoload>");
            assert!(!safe_xml_error(&case));
            case.input_files = original.clone();
            case.input_files
                .insert("inputs/run.php".into(), "<?php exit(0);".into());
            assert!(!safe_xml_error(&case));
            case.input_files = original;
            case.xml_error
                .as_mut()
                .unwrap()
                .push_str("<autoload>must-not-execute.php</autoload>");
            assert!(!safe_xml_error(&case));
        }
    }

    /// Standalone valid XML must never reach this negative-only oracle path.
    #[test]
    fn document_start_fixture_guard_rejects_xml_and_unreviewed_contexts() {
        let mut case = Case {
            id: "guard".into(),
            initial: None,
            read_only_config: false,
            steps: vec![vec!["--standard=broken.xml".into()]],
            expected_codes: vec![16],
            expected_cbf_codes: None,
            input_files: Default::default(),
            symlinks: Default::default(),
            installed_catalog: true,
            bundled_catalog: false,
            missing_standard: false,
            xml_error: Some("not XML".into()),
            standard_markers: vec![],
        };
        assert!(safe_xml_error(&case));
        for source in TAG_ERRORS
            .iter()
            .chain(LEXICAL_ERRORS)
            .chain(QUALIFIED_ERRORS)
            .chain(URI_ERRORS)
            .chain(ATTRIBUTE_ERRORS)
            .chain(SCOPE_ERRORS)
            .chain(EXPANDED_ERRORS)
            .chain(RELATIVE_URI_ERRORS)
        {
            case.xml_error = Some((*source).into());
            assert!(safe_xml_error(&case));
            case.xml_error = Some(format!("{source}<autoload>must-not-execute.php</autoload>"));
            assert!(!safe_xml_error(&case));
        }
        for source in [
            "<ruleset/>",
            "<ruleset xmlns=\"relative\"/>",
            "<!DOCTYPE ruleset SYSTEM 'file:///must-not-read'><ruleset/>",
            "<ruleset><autoload>must-not-execute.php</autoload></ruleset>",
        ] {
            case.xml_error = Some(source.into());
            assert!(!safe_xml_error(&case));
        }
        case.xml_error = Some("x".repeat(4097));
        assert!(!safe_xml_error(&case));
        case.xml_error = Some("".into());
        case.steps[0].push("--help".into());
        assert!(!safe_xml_error(&case));
        case.steps[0].pop();
        case.initial = Some(vec![]);
        assert!(!safe_xml_error(&case));
        case.initial = None;
        case.standard_markers
            .push("src/Standards/Fixture/ruleset.xml".into());
        assert!(!safe_xml_error(&case));
    }
}
