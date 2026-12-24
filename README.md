# typed-memory

**Your agent's memory shouldn't need to dream every night.**

A tiny demo of *formalized agent memory*: a memory entry is not just a
sentence in a Markdown file, but natural-language content inside a typed
shell — and a deterministic checker (no LLM, no tokens) rejects the
failure modes that prose memory cannot catch.

> 记忆形式化：管理方便、能形式化检查、不耗 token。
> LLM 负责提出记忆变更，确定性检查负责类型、冲突、过期、权限和审计——
> 像编译器之于代码。

## Why

Most agent memory today is prose: summaries, notes, RAG chunks. To keep it
tidy, systems periodically ask a model to re-read, merge and rewrite it
("dreaming", "hindsight", consolidation). That costs tokens every night,
and the result drifts — today's merge is not tomorrow's.

Formalizing the shell changes the division of labor:

| | Prose memory | Formalized memory |
|---|---|---|
| Storage | paragraphs | typed entries + natural-language claim |
| Cleanup | nightly LLM rewrite | deterministic rules, milliseconds |
| Inference vs. fact | model's good intentions | type error |
| Expiry | hope someone notices | `valid_until`, checked |
| Conflicts | both versions retrieved | explicit `supersedes`, one winner |
| Audit | "the model summarized it" | who / source / scope / when it yielded |
| Cost of checking | tokens, every time | **0 tokens** |

The LLM still does what it is good at — understanding and *proposing*
memory changes (a memory diff). The checker decides what may merge.

## The typed shell

```text
kind:       fact | preference | inference | procedure | hypothesis
source:     user_statement | observation | document | model_inference
scope:      where this memory applies
visibility: private | group | public
status:     active | superseded | expired | proposed | testing | supported | refuted
valid_until / temporary / supersedes
procedure  additionally requires: trigger + verifier
hypothesis additionally requires: falsifier
inference  additionally requires: confidence in [0, 1]
```

The claim itself stays natural language. What gets formalized is the
envelope: type, provenance, lifetime, scope, state transitions, and how
the memory can be verified.

## Quickstart

```bash
python3 checker.py examples/good.json   # PASS
python3 checker.py examples/bad.json    # FAIL — 6 errors, 0 tokens
python3 -m unittest discover tests
```

`examples/bad.json` deliberately contains the classic failure modes:

```text
✗ [bad1] inference promoted to fact without evidence
✗ [bad2] temporary memory without valid_until
✗ [bad3] procedure without trigger
✗ [bad3] procedure without verifier
✗ [bad4] hypothesis without falsifier
✗ [bad5] conflicts with [m1] on 'answer_style', neither supersedes
```

## Rules enforced

- An **inference** may not quietly become a **fact**.
- **Temporary** memories must carry an expiry; expired ones stop applying.
- A **procedure** without a trigger and a verifier is a slogan, not a rule.
- A **hypothesis** must say what would kill it.
- **Private** memory may not move into a shared scope.
- **Supersession** must point at a real entry, and the old entry must yield
  (no two `&mut Truth`).
- Conflicting active claims on the same key need an explicit winner.

## Where this goes

This is a demo, not a memory system. The natural next steps:

1. **Memory diffs** — agents propose entries; the checker gates the merge,
   like CI for memory.
2. **Regression tests for memory** — after a model or prompt change, assert
   the agent still remembers what it should and has forgotten what it must.
3. **Event-sourced state** — entries as events, current beliefs derived by
   replay, so "why do we believe this?" always has an answer.
4. **A hypothesis ledger** for research agents: claim, evidence, falsifier,
   status (`proposed → testing → supported/refuted`), supersession —
   the same shell, pointed at science.

Think of it as **memory governance**: bosses rarely buy "the agent
remembers better"; they buy cost control, auditability, and not waking up
to an agent that promoted its own guess into company policy.
