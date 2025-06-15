pub fn slugify(string: &str) -> String {
    string
        .to_lowercase()
        .replace([' ', '/', '\\', '?', '=', ';'], "-")
}
