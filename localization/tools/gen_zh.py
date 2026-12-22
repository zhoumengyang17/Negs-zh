# -*- coding: utf-8 -*-
"""Regenerate windows/src/ui/zh.rs from the dictionaries in ../dict.

Usage:
  python gen_zh.py [output_path]          # write generated Rust file
  python gen_zh.py --check [output_path]  # verify file is up to date (exit 1 if not)

Default output: ../overlay/windows/src/ui/zh.rs
Requires Python 3.9+ and no third-party packages.

Besides the exact-match `tr`, the generated file carries two template helpers:
`tf("Reset {title} to Default", &[("title", ...)])` for sentences with named
placeholders and `tfv("Reset to {}", &[...])` for positional `{}` templates.
Both translate the English template through `tr` first and then fill the
arguments, so the same dictionaries drive dynamic strings too.
"""
import argparse
import glob
import json
import os
import re
import sys

here = os.path.dirname(os.path.abspath(__file__))
loc = os.path.dirname(here)
dict_dir = os.path.join(loc, "dict")
default_out = os.path.join(loc, "overlay", "windows", "src", "ui", "zh.rs")
parser = argparse.ArgumentParser(description="Regenerate zh.rs from localization dictionaries")
parser.add_argument("output", nargs="?", default=default_out, help="output Rust file path")
parser.add_argument("--check", action="store_true", help="verify output is up to date without writing")
args = parser.parse_args()
out_path = args.output

zh = {}
for path in [os.path.join(dict_dir, "zh-map.json")] + sorted(glob.glob(os.path.join(dict_dir, "zh-extra-*.json"))):
    with open(path, encoding="utf-8") as f:
        zh.update(json.load(f))

# Group titles are drawn uppercased, so add their upper-case forms.
for k, v in list(zh.items()):
    if k and k.isascii() and k == k.title() and "{" not in k:
        zh.setdefault(k.upper(), v)

# Template entries: every `{name}` a translation mentions must exist in its key.
def names(text):
    return set(re.findall(r"\{([A-Za-z_][A-Za-z0-9_]*)\}", text))

for k, v in zh.items():
    extra = names(v) - names(k)
    if extra:
        raise SystemExit("ERROR: %r translates with unknown placeholder(s): %s" % (k, ", ".join(sorted(extra))))
templates = sorted(k for k in zh if names(k))

def rust_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'

out = [
    "//! Simplified Chinese labels for the Windows interface.",
    "//!",
    "//! Displayed text passes through `tr` at the drawing layer, so internal",
    "//! identifiers, paths and file names keep their English values.",
    "",
    "pub(crate) fn tr(text: &str) -> &str {",
    "    match text {",
]
for k in sorted(zh):
    out.append(f"        {rust_str(k)} => {rust_str(zh[k])},")
out += [
    "        _ => text,",
    "    }",
    "}",
    "",
    "/// Named placeholders in a dictionary entry (`{title}`, `{count}`, ...).",
    "fn placeholders(text: &str) -> Vec<&str> {",
    "    let mut found = Vec::new();",
    "    let mut rest = text;",
    "    while let Some(start) = rest.find('{') {",
    "        rest = &rest[start + 1..];",
    "        let Some(end) = rest.find('}') else { break };",
    "        let name = &rest[..end];",
    "        if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && name.as_bytes()[0].is_ascii_alphabetic() {",
    "            found.push(name);",
    "        }",
    "        rest = &rest[end + 1..];",
    "    }",
    "    found",
    "}",
    "",
    "/// Translates a sentence template with `{name}` placeholders (for example",
    '/// `"Reset {title} to Default"`) and fills each one from `args`. An',
    "/// unknown template stays English, with its placeholders still filled.",
    "pub(crate) fn tf(template: &str, args: &[(&str, &str)]) -> String {",
    "    let mut out = tr(template).to_string();",
    "    for (name, value) in args {",
    '        out = out.replace(&format!("{{{name}}}"), value);',
    "    }",
    "    out",
    "}",
    "",
    '/// Translates a positional template (`"Reset to {}"`) and fills each `{}`',
    "/// in order. Extra arguments are ignored; missing ones leave `{}` in place.",
    "pub(crate) fn tfv(template: &str, args: &[&str]) -> String {",
    "    let mut out = String::new();",
    "    let mut rest: &str = tr(template);",
    "    for value in args {",
    '        match rest.split_once("{}") {',
    "            Some((before, after)) => {",
    "                out.push_str(before);",
    "                out.push_str(value);",
    "                rest = after;",
    "            }",
    "            None => break,",
    "        }",
    "    }",
    "    out.push_str(rest);",
    "    out",
    "}",
    "",
    "#[cfg(test)]",
    "mod tests {",
    "    use super::*;",
    "",
    "    #[test]",
    "    fn templates_fill_named_placeholders() {",
    '        assert_eq!(tf("Reset {title} to Default", &[("title", "曝光")]), "将曝光重置为默认");',
    '        assert_eq!(tf("About {label}", &[("label", "Negs")]), "关于Negs");',
    "        // An unknown template stays English but is still filled.",
    '        assert_eq!(tf("Hello {name}", &[("name", "世界")]), "Hello 世界");',
    "    }",
    "",
    "    #[test]",
    "    fn templates_fill_positional_placeholders_in_order() {",
    '        assert_eq!(tfv("Reset to {}", &["0"]), "重置为 0");',
    '        assert_eq!(tfv("No {} here", &["a", "b"]), "No a here");',
    "    }",
    "",
    "    #[test]",
    "    fn placeholders_round_trip_without_leftovers() {",
    '        assert_eq!(placeholders("{a} and {b}"), vec!["a", "b"]);',
    '        assert_eq!(placeholders("no braces"), Vec::<&str>::new());',
    "    }",
    "}",
    "",
]
expected = "\n".join(out)
if args.check:
    if not os.path.exists(out_path):
        print("ERROR: missing", out_path)
        raise SystemExit(1)
    with open(out_path, encoding="utf-8", newline="") as f:
        actual = f.read().replace("\r\n", "\n")
    if actual != expected:
        print("ERROR: zh.rs is out of date; run: python localization/tools/gen_zh.py")
        raise SystemExit(1)
    print("zh.rs up to date:", len(zh), "entries,", len(templates), "named templates")
else:
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(expected)
    print("zh.rs written:", len(zh), "entries,", len(templates), "named templates ->", out_path)
