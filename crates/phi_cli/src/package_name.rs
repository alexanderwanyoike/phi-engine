//! The npm package name of a new project.

/// Gives the npm package name for a project folder name: lower case, with hyphens in place of
/// spaces. It follows the rules that npm uses for a new package (validate-npm-package-name):
/// only `a-z`, `0-9`, `-`, `.` and `_`, no `.` or `_` first, and at most 214 characters.
pub fn package_name(folder_name: &str) -> Result<String, String> {
    let name = folder_name.to_lowercase().replace(' ', "-");
    let invalid: String = name
        .chars()
        .filter(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '.' | '_')))
        .collect();
    if !invalid.is_empty() {
        return Err(format!("npm names cannot contain \"{invalid}\""));
    }
    if name.is_empty() || name.len() > 214 {
        return Err("npm names must have 1 to 214 characters".to_string());
    }
    if name.starts_with('.') || name.starts_with('_') {
        return Err("npm names cannot start with \".\" or \"_\"".to_string());
    }
    if name == "node_modules" || name == "favicon.ico" {
        return Err(format!("npm does not accept the name \"{name}\""));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::package_name;

    #[test]
    fn spaces_become_hyphens_and_letters_become_lower_case() {
        assert_eq!(package_name("My Game 2").as_deref(), Ok("my-game-2"));
    }

    #[test]
    fn names_that_npm_refuses_give_the_reason() {
        assert!(package_name("game!").unwrap_err().contains('!'));
        assert!(package_name("_game").is_err());
        assert!(package_name("node_modules").is_err());
        assert!(package_name(&"a".repeat(215)).is_err());
    }
}
