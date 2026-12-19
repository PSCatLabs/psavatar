// CLI checks run without Flite, audio devices or an encoder.
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn reject_bad_movie_requests_before_synthesis() {
    let dir = tempfile::tempdir().unwrap();
    let request = |args: &[&str], script: &str, expected: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_psavatar"))
            .current_dir(dir.path())
            .arg("movie")
            .args(args)
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if !script.is_empty() {
            child
                .stdin
                .take()
                .unwrap()
                .write_all(script.as_bytes())
                .unwrap();
        }
        let result = child.wait_with_output().unwrap();
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && error.contains(expected),
            "{error}"
        );
    };
    let take = ["companion", "take.mp4"];
    request(&["missing", "take.mp4"], "", "unknown actor");
    request(&["companion", "take.wav"], "", "Expected OUT.mp4");
    request(
        &["companion", "take.mp4", "--delivery", "bad"],
        "",
        "Unknown delivery",
    );
    request(
        &["companion", "take.mp4", "--voice", "unknown"],
        "",
        "Unknown voice",
    );
    request(&["lumen", "take.mp4"], "", "Specify --voice");
    request(&take, "   ", "Expected spoken text");
    request(&take, &"a".repeat(601), "600 bytes");
    assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    std::fs::write(dir.path().join("take.mp4"), "existing").unwrap();
    request(&take, "", "already exists");
    assert_eq!(
        std::fs::read(dir.path().join("take.mp4")).unwrap(),
        b"existing"
    );
}
