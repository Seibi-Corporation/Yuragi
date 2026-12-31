//! The repository is public: the brand book and other projects stay out.

use std::process::Command;

#[test]
fn no_private_file_is_in_the_repository() {
    let listed = Command::new("git").args(["ls-files"]).output().unwrap();
    let files = String::from_utf8(listed.stdout).unwrap().to_lowercase();
    for word in ["brand_guidelines", "yuragi_brand.zip", "seibi"] {
        assert!(!files.contains(word), "a file with \"{word}\" is in the repository");
    }
    for ending in [".pdf", ".pptx"] {
        assert!(
            !files.lines().any(|file| file.ends_with(ending)),
            "a {ending} is in the repository"
        );
    }
}
