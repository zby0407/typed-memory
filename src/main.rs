use typed_memory::memory::MEMORY;
use typed_memory::{check_conflicts, ClaimRecord, Date};

fn main() {
    println!("typed-memory: {} entries stored as Rust code", MEMORY.len());
    for entry in MEMORY {
        println!("  [{:>10}] {}", entry.kind(), entry.claim());
    }

    // Runtime checks cover only what types cannot know: today's date and
    // colliding active claims. Everything else already failed to compile.
    let today = Date::new(2026, 12, 24);
    let expired = MEMORY
        .iter()
        .filter(|e| match e {
            typed_memory::memory::Stored::Inference(t) => t.is_expired(today),
            _ => false,
        })
        .count();

    let records = [
        ClaimRecord { key: "answer_style", claim: "concise", active: true },
        ClaimRecord { key: "answer_style", claim: "detailed", active: false },
    ];
    let conflicts = check_conflicts(&records);

    println!(
        "\nruntime checks: {} expired, {} conflicts — checked with 0 tokens.",
        expired,
        conflicts.len()
    );
    println!("structural checks: done by the compiler, before this binary existed.");
}
