use rand::Rng;

/// Generate a random lowercase string of given length.
/// Maps to C# `RandomUtils.RandomStringWithoutUppercase`.
pub fn random_string_lowercase(length: usize) -> String {
    let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyz".chars().collect();
    let mut rng = rand::thread_rng();
    (0..length).map(|_| chars[rng.gen_range(0..chars.len())]).collect()
}

/// Generate a random alphanumeric string (upper + lower + digits).
/// Maps to C# `RandomUtils.RandomString`.
pub fn random_string(length: usize) -> String {
    let chars: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
        .chars()
        .collect();
    let mut rng = rand::thread_rng();
    (0..length).map(|_| chars[rng.gen_range(0..chars.len())]).collect()
}

/// Generate a random numeric string.
/// Maps to C# `RandomUtils.RandomNumber`.
pub fn random_number_string(length: usize) -> String {
    let chars: Vec<char> = "0123456789".chars().collect();
    let mut rng = rand::thread_rng();
    (0..length).map(|_| chars[rng.gen_range(0..chars.len())]).collect()
}

/// Pick a random item from a slice. Returns None if the slice is empty.
pub fn random_item<T>(items: &[T]) -> Option<&T> {
    if items.is_empty() {
        return None;
    }
    let mut rng = rand::thread_rng();
    Some(&items[rng.gen_range(0..items.len())])
}
