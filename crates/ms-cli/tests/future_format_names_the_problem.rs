//! A reserved-tag (future format) ms1 exits 3 and says why (architect
//! crash-sweep-exit-sets Q4 E4). Every reading verb, `verify` included, prints
//! nothing on stdout and the one error line on stderr: a card this ms cannot
//! read was not checked, so nothing may look like success (Brian, 2026-11-28).

use assert_cmd::Command;
use ms_codec::codex32::{Codex32String, Fe};

const LINE: &str = "error: tag \"seed\" is planned but not yet supported by this ms (no seed or xprv card can be read yet); nothing was checked";

fn reserved_tag_ms1() -> String {
    let mut data = vec![0x00u8];
    data.extend_from_slice(&[0xAAu8; 16]);
    Codex32String::from_seed("ms", 0, "seed", Fe::S, &data)
        .unwrap()
        .to_string()
}

#[test]
fn a_reserved_tag_exits_3_with_the_error_line() {
    let mut wrong = Vec::new();
    for args in [
        vec!["verify", "-"],
        vec!["decode", "-"],
        vec!["derive", "-"],
        vec!["hashlock", "-"],
        vec!["repair", "--ms1", "-"],
    ] {
        let o = Command::cargo_bin("ms")
            .unwrap()
            .args(&args)
            .write_stdin(reserved_tag_ms1())
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        if o.status.code() != Some(3) || !o.stdout.is_empty() || err.lines().last() != Some(LINE) {
            wrong.push(format!(
                "{args:?}: {:?}, stdout {:?}, stderr {err:?}",
                o.status.code(),
                String::from_utf8_lossy(&o.stdout)
            ));
        }
    }
    assert!(wrong.is_empty(), "exit 3 without the line: {wrong:#?}");
}
