<!-- SPDX-License-Identifier: MIT -->
# Recheck the proposed packet

This checks schemas, authored example bytes/structural labels, source identities
and planned-case inventory. It does not run a transport or predict diagnostic
precedence, process behavior or domain equivalence. Run from the repository root
with Python 3 and the already installed `jsonschema` package; a missing package
is blocked static verification, not success. No network resolver or product
runtime is used.

Run on the committed proposal branch before merge, with an up-to-date local
`origin/main` and enough Git history to resolve the common ancestor and the
original source blobs. The scope check compares both the committed head and the working
tree with that ancestor. Only the scope base moves when the proposal branch incorporates main.

```sh
python3 - <<'PY'
from pathlib import Path
from jsonschema import Draft202012Validator
import hashlib, json, struct, subprocess
if not __debug__:
    raise SystemExit("Run Python with assertions enabled")
root = Path("docs/proposals/m4-02-readonly-transport")
validators = {}
for kind, name in [
    ("request", "request-header.schema.json"),
    ("response", "response-header.schema.json"),
    ("narrative", "narrative-projection-view.schema.json"),
]:
    schema = json.loads((root / name).read_bytes())
    Draft202012Validator.check_schema(schema)
    validators[kind] = Draft202012Validator(schema)
manifest = json.loads((root / "examples/manifest.json").read_bytes())
assert manifest["stage"] == "authored_G2_proposed_examples_not_runtime_receipts"
assert len(manifest["files"]) == 21
assert len({item["path"] for item in manifest["files"]}) == 21
labels = 0
for item in manifest["files"]:
    raw = (root / "examples" / item["path"]).read_bytes()
    assert len(raw) == item["bytes"], item["path"]
    assert hashlib.sha256(raw).hexdigest() == item["sha256"], item["path"]
    if item["schema_valid"] is None:
        continue  # corrupt/duplicate/truncated frame: indexed authored vector only
    if item["kind"].endswith("_frame"):
        assert raw[:4] == b"STRO"
        size = struct.unpack(">I", raw[4:8])[0]
        assert 1 <= size <= 16384 and 8 + size <= len(raw)
        header = json.loads(raw[8:8 + size])
        assert 8 + size + sum(b["byte_length"] for b in header["buffers"]) == len(raw)
        kind = "request" if item["kind"].startswith("request") else "response"
    else:
        header = json.loads(raw)
        kind = "narrative" if item["kind"] == "narrative_projection" else item["kind"].split("_")[0]
    assert validators[kind].is_valid(header) is item["schema_valid"], item["path"]
    labels += 1
assert labels == 17
for kind in ("request", "response"):
    schema = validators[kind].schema
    rid = schema["properties"]["request_id"]
    for bad in ("", "x\n", "x\r", "x\u2028", "x\u2029", "x\x00", "x" * 65, "é"):
        assert not Draft202012Validator(rid).is_valid(bad), repr(bad)
    assert Draft202012Validator(rid).is_valid("a" * 64)
plan = json.loads((root / "cases.json").read_bytes())
scope_base = subprocess.check_output(["git", "merge-base", "HEAD", "origin/main"], text=True).strip()
if scope_base == subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip():
    raise SystemExit("Check out the open proposal branch before checking its scope")
assert len(plan["cases"]) == 64
assert len({c["id"] for c in plan["cases"]}) == 64
assert {c["group"] for c in plan["cases"]} == {f"TS-G{i:02}" for i in range(1, 13)}
assert all(c["state"] == "planned_not_executed" for c in plan["cases"])
assert plan["base_sha"] == "62541d91c0c52ec6e49b5dc9c8350e92e83b409a"
assert len(plan["sources"]) == len({item["path"] for item in plan["sources"]}) == 13
for field in ("runtime_cases_executed", "human_observations", "host_observations"):
    assert type(plan[field]) is int and plan[field] == 0, field
for item in plan["sources"]:
    raw = subprocess.check_output(["git", "cat-file", "blob", plan["base_sha"] + ":" + item["path"]])
    assert raw == Path(item["path"]).read_bytes()
    assert len(raw) == item["bytes"] and hashlib.sha256(raw).hexdigest() == item["sha256"]
runtime = ["crates", "contracts", "tests", "examples", "scripts", "skills", ".github",
           "Cargo.toml", "Cargo.lock", "package.json", "package-lock.json"]
for target in (["HEAD"], []):
    subprocess.run(["git", "diff", "--exit-code", "--name-only", scope_base, *target, "--", *runtime],
                   check=True)
print(json.dumps({"scope_base": scope_base, "source_base": plan["base_sha"],
                  "schemas": 3, "indexed_authored_examples": 21, "schema_labels_checked": labels,
                  "source_git_identities": len(plan["sources"]), "planned_cases": 64,
                  "transport_runtime_cases_executed": 0, "human_observations": 0, "host_observations": 0}))
PY
```

The unlabelled corrupt/duplicate/truncated binary vectors are hash-checked only;
future G3 tests must assert their runtime diagnoses. A structurally valid frame
with wrong association is intentionally schema-valid but invalid for its call.
The recorded request-ID counterexample is a G2 schema correction, not product
RED/GREEN. Old source fixtures and receipt bytes are read from their actual Git
blobs and remain unchanged.

## Base synchronization · 2026-11-17

The source-identity base in `cases.json` remains
`62541d91c0c52ec6e49b5dc9c8350e92e83b409a`. Its 13 pinned source files,
all three proposed schemas, 21 authored example files, the 64 planned cases,
protocol and TypeScript view definitions are unchanged from the G2 candidate
`c477bf98bcc73e1bf304807cc5392bf45cc9f399`.

After main advanced through PR #152, the scope comparison was updated to
`26602d37d849d06ceac1d4a09f7ca19d2949c990`. Following PR #153, the scope
comparison used main `04d2ac6f5cdb43d16cc7e4c94a2ad14fad49974d`.
This keeps unrelated, already-merged research work out of the transport PR
diff. All append-only evidence attribute rules are retained. Historical static
receipts remain evidence for their original source revisions; they are not
rewritten as checks of the synchronized head. No transport contract or runtime
implementation is changed, and full G2 adoption remains pending.

來源身分仍以 `cases.json` 記錄的 `62541d9` 為準。合併前請先更新本機
`origin/main`，再從已提交的提案分支執行。PR 範圍檢查以兩者的共同祖先
為準。所有原始證據 Git attributes 均保留。契約、範例、64 項
待實作案例與歷史收據不變，Draft 與完整 G2 待採納狀態亦不變。

## Replay controls · 2026-12-12

On the original proposal, deleting a source entry, replacing one with a
duplicate, or setting either observation counter to 1 still allowed the
static replay to succeed. For each control, make one change in memory
immediately after loading `plan`. Leave the files on disk unchanged.

```python
plan["sources"].pop()
# Or, on separate runs with fresh plan data, use one line below.
# plan["sources"][0] = plan["sources"][1]
# plan["human_observations"] = 1
# plan["host_observations"] = 1
```

All four now fail assertions. The unchanged proposal still passes.
The check pins the source revision and requires 13 distinct source paths,
21 distinct examples, 17 structural labels and zero recorded observations.
The proposed protocol, examples, planned cases and historical receipts
remain unchanged. Full G2 adoption and runtime verification are pending.
