pub(crate) struct JjBookmarkOnClickValue {
    pub(crate) bookmark_name: String,
    pub(crate) is_remote_only: bool,
}

pub(crate) fn filter_jj_bookmark_values(values_opt: Option<Vec<String>>) -> Option<Vec<String>> {
    values_opt.map(|values| {
        values
            .iter()
            .filter_map(|line| parse_jj_bookmark_line(line))
            .filter(|v| !v.is_remote_only)
            .map(|v| v.bookmark_name)
            .collect()
    })
}

fn parse_jj_bookmark_line(line: &str) -> Option<JjBookmarkOnClickValue> {
    if line.trim().is_empty() {
        return None;
    }
    // Skip indented lines — these are remote-tracking continuations like "  @origin: ..."
    if line.starts_with(' ') || line.starts_with('\t') {
        return None;
    }
    // Format: "name: change_id commit_id description" or "name@remote: ..."
    let (name_part, _rest) = line.split_once(':')?;
    let name = name_part.trim();
    if name.is_empty() {
        return None;
    }
    // A name containing '@' is a remote tracking bookmark, not a local one
    let is_remote_only = name.contains('@');
    Some(JjBookmarkOnClickValue {
        bookmark_name: name.to_string(),
        is_remote_only,
    })
}

/// Returns `true` when `name` looks like a plausible jj bookmark name.
///
/// Errs on the side of permissiveness — jj itself will reject borderline
/// cases and the user will see the error in the terminal.
pub(crate) fn is_plausible_new_bookmark_name(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with('-') {
        return false;
    }
    if trimmed.chars().any(char::is_whitespace) {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_jj_bookmark_values_parses_local_bookmarks() {
        let values = Some(vec![
            "master: sqttomzw 37df9ef2 Some commit message".to_string(),
            "feature-x: yyyyyyyy 12345678 Another commit".to_string(),
        ]);
        let result = filter_jj_bookmark_values(values).unwrap();
        assert_eq!(result, vec!["master", "feature-x"]);
    }

    #[test]
    fn test_filter_jj_bookmark_values_skips_remote_only() {
        let values = Some(vec![
            "master@origin: sqttomzw 37df9ef2 Some commit".to_string(),
            "local-bookmark: aaaaaaaa 11111111 Local".to_string(),
        ]);
        let result = filter_jj_bookmark_values(values).unwrap();
        assert_eq!(result, vec!["local-bookmark"]);
    }

    #[test]
    fn test_filter_jj_bookmark_values_skips_indented_tracking_lines() {
        let values = Some(vec![
            "master: sqttomzw 37df9ef2 Some commit".to_string(),
            "  @origin: sqttomzw 37df9ef2 (ahead by 0)".to_string(),
            "feature: zzzzzzzz 99999999 Feature work".to_string(),
        ]);
        let result = filter_jj_bookmark_values(values).unwrap();
        assert_eq!(result, vec!["master", "feature"]);
    }

    #[test]
    fn test_filter_jj_bookmark_values_handles_empty_input() {
        let result = filter_jj_bookmark_values(Some(vec![])).unwrap();
        assert!(result.is_empty());

        let result = filter_jj_bookmark_values(None);
        assert!(result.is_none());
    }

    #[test]
    fn test_is_plausible_new_bookmark_name_accepts_typical_names() {
        for name in ["feature/xyz", "fix-123", "release-v1", "main", "my-branch"] {
            assert!(
                is_plausible_new_bookmark_name(name),
                "expected {name:?} to be accepted",
            );
        }
    }

    #[test]
    fn test_is_plausible_new_bookmark_name_rejects_empty_or_whitespace() {
        for name in ["", "   ", "\t\n"] {
            assert!(
                !is_plausible_new_bookmark_name(name),
                "expected {name:?} to be rejected",
            );
        }
    }

    #[test]
    fn test_is_plausible_new_bookmark_name_rejects_leading_dash() {
        assert!(!is_plausible_new_bookmark_name("-foo"));
        assert!(!is_plausible_new_bookmark_name("--all"));
    }

    #[test]
    fn test_is_plausible_new_bookmark_name_rejects_internal_whitespace() {
        assert!(!is_plausible_new_bookmark_name("my bookmark"));
        assert!(!is_plausible_new_bookmark_name("foo\tbar"));
    }
}
