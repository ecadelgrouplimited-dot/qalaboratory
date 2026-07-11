//! Autonomous QA Laboratory — minimal buildable entry point.

/// Returns the laboratory banner shown on startup.
pub fn banner() -> String {
    "autonomous QA laboratory".to_string()
}

fn main() {
    println!("{}", banner());
}

#[cfg(test)]
mod tests {
    use super::banner;

    #[test]
    fn banner_is_nonempty() {
        let b = banner();
        assert!(!b.is_empty());
        assert!(b.contains("QA"));
    }
}
