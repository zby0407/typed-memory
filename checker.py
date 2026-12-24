#!/usr/bin/env python3
"""A tiny deterministic checker for formalized agent memory.

No LLM, no tokens: memory entries carry a typed shell
(kind / source / scope / validity / supersession / visibility),
and plain rules reject the failure modes prose memory cannot catch.

Run:  python3 checker.py examples/bad.json
"""
import json
import sys
from datetime import date

KINDS = {"fact", "preference", "inference", "procedure", "hypothesis"}
SOURCES = {"user_statement", "observation", "document", "model_inference"}
STATUSES = {"active", "superseded", "expired", "refuted", "supported", "testing", "proposed"}
VISIBILITIES = {"private", "group", "public"}


def check(entries, today=None):
    today = today or date.today()
    errors = []
    by_id = {}
    for e in entries:
        i = e.get("id")
        if not i:
            errors.append("[?] entry without id")
        elif i in by_id:
            errors.append(f"[{i}] duplicate id")
        else:
            by_id[i] = e

    for e in entries:
        i, kind = e.get("id", "?"), e.get("kind")

        def err(msg):
            errors.append(f"[{i}] {msg}")

        if kind not in KINDS:
            err(f"unknown kind {kind!r}")
            continue
        if not e.get("claim"):
            err("missing claim")
        if e.get("source") not in SOURCES:
            err("missing/unknown source")
        if e.get("status", "active") not in STATUSES:
            err(f"unknown status {e.get('status')!r}")
        if e.get("visibility", "private") not in VISIBILITIES:
            err(f"unknown visibility {e.get('visibility')!r}")
        if not e.get("scope"):
            err("no scope: where does this apply?")

        # An inference may not quietly become a fact.
        if kind == "fact" and e.get("source") == "model_inference":
            err("inference promoted to fact without evidence")
        if kind == "inference":
            c = e.get("confidence")
            if c is None:
                err("inference without confidence")
            elif not isinstance(c, (int, float)) or not 0 <= c <= 1:
                err("confidence must be a number in [0, 1]")

        # Temporary states must carry an expiry, and expired ones stop applying.
        if e.get("temporary") and not e.get("valid_until"):
            err("temporary memory without valid_until")
        if e.get("valid_until"):
            try:
                until = date.fromisoformat(e["valid_until"])
            except ValueError:
                err(f"valid_until is not an ISO date: {e['valid_until']!r}")
            else:
                if until < today and e.get("status", "active") == "active":
                    err(f"expired {e['valid_until']} but still active")

        # Private memory may not move into a shared context.
        if e.get("visibility") == "private" and e.get("scope") in {"group", "public"}:
            err("private memory scoped to a shared context")

        # A procedure without trigger + verifier is a slogan, not a rule.
        if kind == "procedure":
            if not e.get("trigger"):
                err("procedure without trigger")
            if not e.get("verifier"):
                err("procedure without verifier")

        # A hypothesis must say what would kill it.
        if kind == "hypothesis" and not e.get("falsifier"):
            err("hypothesis without falsifier")

        # Supersession must point at something real, and the old entry must yield.
        sup = e.get("supersedes")
        if sup:
            if sup not in by_id:
                err(f"supersedes unknown id {sup!r}")
            elif by_id[sup].get("status", "active") == "active":
                err(f"supersedes {sup} but it is still active (two &mut Truth)")

    # Conflicting active claims on the same key need an explicit winner.
    seen = {}
    for e in entries:
        if e.get("status", "active") != "active" or not e.get("key"):
            continue
        k = (e["key"], e.get("scope"))
        if k in seen and seen[k].get("claim") != e.get("claim"):
            errors.append(
                f"[{e.get('id')}] conflicts with [{seen[k].get('id')}] "
                f"on {k[0]!r}, neither supersedes"
            )
        seen[k] = e
    return errors


def main(argv):
    path = argv[1] if len(argv) > 1 else "examples/good.json"
    with open(path, encoding="utf-8") as f:
        entries = json.load(f)
    errors = check(entries)
    for e in errors:
        print("✗", e)
    print(
        f"\n{len(entries)} entries, {len(errors)} errors "
        f"({'PASS' if not errors else 'FAIL'}) — checked with 0 tokens."
    )
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
