fn is_palindrome(s: &str) -> bool {
    let clean: Vec<char> = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    clean.iter().eq(clean.iter().rev())
}

fn main() {
    println!("{}", is_palindrome("Never odd or even"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_palindromes() {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
    }

    #[test]
    fn rejects_non_palindromes() {
        assert!(!is_palindrome("rust"));
        assert_ne!(is_palindrome("hello"), true);
    }
}
