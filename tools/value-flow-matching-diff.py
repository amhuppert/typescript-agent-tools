"""Classify saved V6 CLI comparisons. See docs/value-flow-matching-evidence.md.

strict: the compare-pre report (and its sibling JSONL of byte differences).
tokens: the sample and two complete token-differential JSONL files.
For changed requests, --audit is the scratch binary that prints dispatch and
call crossings while reproducing the pre-change answer. Its ordinary paired
mode also lists the reachable incoming edges of the shared thrown terminal.
"""

import argparse
import collections
import json
import os
from pathlib import Path
import subprocess


def lines(path):
    with path.open() as stream:
        for line in stream:
            if line.strip():
                yield json.loads(line)


def key(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def site(item):
    return {k: v for k, v in item.items() if k != "path"}


def audit(binary, row, unpaired):
    env = os.environ.copy()
    if unpaired:
        env["V6_UNPAIRED"] = "1"
    run = subprocess.run([binary, *row["argv"]], cwd=row["cwd"], env=env,
                         capture_output=True, text=True, check=False)
    expected = row["pre" if unpaired else "candidate"]
    assert run.returncode == expected["status"] and run.stdout == expected["stdout"], (
        "diagnostic build did not reproduce the public answer", row["argv"])
    records = collections.defaultdict(list)
    ordinary = []
    for line in run.stderr.splitlines(keepends=True):
        tag, _, data = line.partition(" ")
        if tag in ("v6-dispatch", "v6-crossed", "v6-terminal"):
            records[tag].append(json.loads(data))
        else:
            ordinary.append(line)
    assert "".join(ordinary) == expected["stderr"]
    assert any(records["v6-dispatch"]), ("changed program without project dispatch", row["cwd"])
    return records


def classify(row, binary, counts):
    old, new = (json.loads(row[k]["stdout"]) for k in ("pre", "candidate"))
    assert row["pre"]["stderr"] == row["candidate"]["stderr"]
    before = audit(binary, row, True)
    crossed = {key([w["site"], w["path"]]): w for w in before["v6-crossed"]}
    changes = []
    for name, left, right in (("result", old.pop("results"), new.pop("results")),
                              ("unknown", old["coverage"].pop("unknowns"), new["coverage"].pop("unknowns"))):
        # Preserve multiplicity if different graph nodes render the same site.
        # Match identical witnesses first so a removed sibling is visible.
        by_site = collections.defaultdict(list)
        for item in right:
            by_site[key(site(item))].append(item)
        unmatched = []
        for item in left:
            bucket = by_site[key(site(item))]
            if item in bucket:
                bucket.remove(item)
            else:
                unmatched.append(item)
        lost = []
        for item in unmatched:
            bucket = by_site[key(site(item))]
            other = bucket.pop(0) if bucket else None
            if other is None:
                lost.append(item)
            proof = crossed.get(key([site(item), item["path"]]))
            change = dict(kind=name, difference="removed" if other is None else "witness",
                          before=item, proof=proof or "read by hand")
            if other is not None:
                change["after"] = other
            changes.append(change)
        gained = [item for bucket in by_site.values() for item in bucket]
        if gained:
            assert name == "unknown" and len(gained) == 1 and old["outcome"] == new["outcome"] == "partial", gained
            after = audit(binary, row, False)
            def exit_site(item):
                return key([item["location"], item["message"]])

            previous = [exit_site(v) for v in before["v6-terminal"]]
            remaining = [exit_site(v) for v in after["v6-terminal"]]
            assert previous and remaining and exit_site(gained[0]) == remaining[0]
            gone = [item for item in lost if exit_site(item) == previous[0]]
            assert len(gone) == 1 and gone[0]["reason"] == gained[0]["reason"] == "external_code"
            change = next(c for c in changes if c["before"] == gone[0])
            assert isinstance(change["proof"], dict), "old representative lacks a mismatched call"
            retained = previous[0] in remaining
            counts["previous thrown exit " + ("still reachable" if retained else "unreachable")] += 1
            change.update(difference="thrown exit replaced", after=gained[0],
                          previous_exit_still_reachable=retained)
    for side, doc in (("pre", old), ("candidate", new)):
        assert doc["outcome"] == doc["coverage"].pop("status")
        status = doc.pop("outcome")
        assert row[side]["status"] == {"complete": 0, "partial": 1}[status]
    assert old == new, ("non-flow change", old, new)
    assert changes, "changed bytes lack a classified difference"
    counts["changed requests"] += 1
    if row["pre"]["status"] != row["candidate"]["status"]:
        assert (row["pre"]["status"], row["candidate"]["status"]) == (1, 0)
        counts["partial to complete"] += 1
    for change in changes:
        counts[change["difference"] + " " + change["kind"]] += 1
        if change["proof"] == "read by hand":
            counts["items for manual review"] += 1
    return dict(cwd=row["cwd"], argv=row["argv"], changes=changes)


def token_rows(paths):
    sample, left, right = paths
    tokens = json.loads(sample.read_text())
    for n, (old, new) in enumerate(zip(lines(left), lines(right), strict=True)):
        index, direction = n // 2, ["--sources", "--sinks"][n % 2]
        assert (old["i"], old["direction"]) == (new["i"], new["direction"]) == (index, direction)
        for answer in (old, new):
            assert answer["status"] in (0, 1, 2)
            error = json.loads(answer["stdout"]).get("error") or {}
            assert error.get("kind") != "Internal" and "Internal" not in answer["stderr"]
        t = tokens[index]
        yield dict(cwd=t["dir"], argv=["--value-flow", "--direct", "--json", "--project",
                   "tsconfig.json", "--at", f'{t["line"]}:{t["column"]}', t["file"], direction],
                   pre=old, candidate=new)
    assert n + 1 == 2 * len(tokens)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--audit", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--strict", type=Path)
    group.add_argument("--tokens", type=Path, nargs=3, metavar=("SAMPLE", "OLD", "NEW"))
    args = parser.parse_args()
    counts = collections.Counter()
    if args.strict:
        totals = json.loads(args.strict.read_text())
        assert totals["requests"] == 3144 and totals["internalBefore"] == totals["internal"] == 0
        counts["identical bytes"] = totals["identicalBytes"]
        rows = lines(args.strict.with_suffix(".jsonl"))
    else:
        rows = token_rows(args.tokens)
    with args.out.open("w") as stream:
        for row in rows:
            if row["pre"] == row["candidate"]:
                counts["identical bytes"] += 1
            else:
                classification = classify(row, args.audit.resolve(), counts)
                stream.write(json.dumps(classification) + "\n")
    if args.strict:
        assert counts["identical bytes"] + counts["changed requests"] == 3144
    print(json.dumps(counts, sort_keys=True))


if __name__ == "__main__":
    main()
