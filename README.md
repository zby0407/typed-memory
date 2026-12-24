# typed-memory

**Your agent's memory shouldn't need to dream every night.
Store it as Rust code, and bad memory won't even compile.**

> 记忆形式化，做绝一点：直接用 Rust 写，记忆用 Rust 存。
> LLM 负责提出记忆变更，编译器负责类型、冲突、过期、权限和审计。

Most agent memory is prose — Markdown notes, summaries, RAG chunks — kept
tidy by periodically asking a model to re-read, merge and rewrite it
("dreaming", "hindsight", consolidation). That costs tokens every night,
and the result drifts.

Here, memory is code. [`src/memory.rs`](src/memory.rs) is the database:
entries are typed values, reviewed and diffed like code. The failure
modes of prose memory are not lint warnings. They are compile errors,
proven by `compile_fail` doctests in [`src/lib.rs`](src/lib.rs):

```rust
// ✗ does not compile: an inference is not evidence
Fact::private("the user wants to switch vendors", ModelInference, "sales")

// ✗ does not compile: a procedure without a verifier is a slogan
Procedure::group("be careful when deploying", "deploy", "repo/deploy")

// ✗ does not compile: a hypothesis must say what would kill it
Hypothesis::group("a bigger model will fix quality", "service/api", HypothesisStatus::Testing)

// ✗ does not compile: temporary memory must carry an expiry
Temporary::new(entry)

// ✗ does not compile: private memory cannot move into a shared context
share_to_group(&Fact::private("salary band", Evidence::Document, "hr"))

// ✗ does not compile: superseded truth cannot keep acting (use of moved value)
let (superseded, new) = supersede(old, replacement);
old.entry()
```

## Quickstart

```bash
cargo run    # print the stored memory + runtime checks (0 tokens)
cargo test   # 5 runtime tests + 7 compile-fail doctests
```

## How it works

Each entry type makes its invariants unrepresentable to violate:

| Entry | Required by construction |
|---|---|
| `Fact` | `Evidence` (user statement / observation / document) — never `ModelInference` |
| `Preference` | a source; "the model feels like it" is not one |
| `Inference` | `Confidence` in [0, 1], checked in const context |
| `Procedure` | `trigger` + `verifier` |
| `Hypothesis` | `falsifier` + status (`Proposed → Testing → Supported/Refuted`) |
| `Temporary<T>` | `valid_until` date, a required constructor argument |
| `Memory<T, Private>` | cannot be passed where `Shareable` is required |
| `Active<T>` → `Superseded<T>` | supersession consumes ownership; no two `&mut Truth` |

The claim itself stays natural language. What gets formalized is the
envelope: type, provenance, lifetime, visibility, state transitions, and
how the memory can be verified.

What types cannot know — today's date, two active claims colliding on the
same key — stays a tiny deterministic runtime check. Still 0 tokens.

## Why bosses might like it

- **Cost**: checking is compilation + milliseconds of rules, not a nightly
  LLM consolidation bill.
- **Audit**: who wrote it, from what evidence, when it expires, what
  superseded it — all in version control, all diffable.
- **Safety**: an agent cannot promote its own guess into company policy,
  leak private memory into a group context, or keep acting on superseded
  truth. Not "should not" — *cannot*, the code does not compile.
- **Portability**: the memory is a Rust crate, not rows in one vendor's
  vector store.

## Where this goes

1. **Memory diffs** — agents propose entries as code; `cargo test` gates
   the merge, like CI for memory.
2. **Memory regression tests** — after a model or prompt change, assert
   the agent still remembers what it should and has forgotten what it must.
3. **Event-sourced state** — entries as events, current beliefs derived by
   replay, so "why do we believe this?" always has an answer.
4. **A hypothesis ledger** for research agents — the same shell, pointed
   at science: claim, evidence, falsifier, status, supersession.
