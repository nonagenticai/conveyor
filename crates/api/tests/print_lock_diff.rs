//! Throwaway: print the operations whose lock entry differs from the committed lock.
#[test]
fn print_lock_diff() {
    let document = conveyor_api::openapi();
    let lock = conveyor_actions::lock::read(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../served-spec.lock.json"),
    )
    .expect("the lock");
    for (key, hash) in conveyor_actions::lock::operations(&document) {
        if lock.operations.get(&key) != Some(&hash) {
            println!("LOCKDIFF {key} {hash}");
        }
    }
    panic!("the diff is printed above");
}
