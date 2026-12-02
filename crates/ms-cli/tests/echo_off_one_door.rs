//! hashlock-echo-bool-ignored: every secret read that turns a terminal's echo
//! off goes through `passphrase_input::echo_off_or_warn`, which warns when the
//! echo stays on. A read site that called `EchoOff::new`/`new_on` itself could
//! drop the "echo disabled" bool and read a secret visibly with no warning.
//! The prompted passphrase reader (`passphrase_input.rs`) keeps its own
//! "(input will be visible)" prompt and is the one file allowed the direct call.

#[test]
fn only_passphrase_input_calls_echo_off_directly() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    let mut stack = vec![src];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && p.file_name().is_some_and(|n| n != "passphrase_input.rs")
            {
                let text = std::fs::read_to_string(&p).unwrap();
                for (i, line) in text.lines().enumerate() {
                    if line.contains("EchoOff::new") {
                        hits.push(format!("{}:{}: {}", p.display(), i + 1, line.trim()));
                    }
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "read sites call EchoOff directly (use echo_off_or_warn):\n{}",
        hits.join("\n")
    );
}
