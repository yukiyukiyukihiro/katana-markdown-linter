import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const require = createRequire(resolve(process.argv[2], "package.json"));
const load = (id) => import(pathToFileURL(require.resolve(id)));
const { lint } = await load("markdownlint/sync");
const { applyFixes, getVersion } = await load("markdownlint");
const baseline = JSON.parse(readFileSync("tests/fixtures/upstream-golden-baseline.json", "utf8"));

function diagnostic(rule_id, line, column, end_line, end_column, fixable) {
  return { rule_id, line, column, end_line, end_column, fixable };
}

function normalize(rule, source, errors) {
  const lines = source.split(/\r?\n/);
  // MD060 は表全体を一括修正するため、単一表の入力だけを集約する。
  if (rule === "MD060" && errors.length > 0) {
    assert.equal(lines.at(-1), "");
    assert(lines.slice(0, -1).every((row) => row.startsWith("|") && row.endsWith("|")));
    return [diagnostic(rule, 1, 1, lines.length, 1, errors.every((e) => e.fixInfo))];
  }
  return errors.map(({ lineNumber: line, errorRange, fixInfo }) => {
    const text = lines[line - 1];
    const [start, length] = errorRange ?? [1, text.length];
    // 上流は UTF-16、KML は UTF-8 のバイト列を基準とする。
    const column = (index) => Buffer.byteLength(text.slice(0, index - 1)) + 1;
    return diagnostic(rule, line, column(start), line, column(start + length), Boolean(fixInfo));
  });
}

const cases = baseline.cases.filter((item) => item.options);
assert(cases.length > 0);
assert.equal(getVersion(), baseline.oracle_version);
for (const test of cases) {
  const { rule_id: rule, source, options, fixture } = test;
  // MD052 と MD053 は共有の参照索引を使うため、micromark を必要とする MD054 も有効にする。
  const config = { default: false, MD054: true, [rule]: options };
  const results = lint({ strings: { input: source }, config }).input;
  const errors = results.filter((e) => e.ruleNames[0] === rule);
  const label = `${rule} / ${fixture}`;
  assert.deepEqual(normalize(rule, source, errors), test.expected, label);
  assert.equal(applyFixes(source, errors), test.expected_fixed_output ?? source, label);
}
console.log(`markdownlint ${getVersion()}: ${cases.length} pinned cases matched`);
