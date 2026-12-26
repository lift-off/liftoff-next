/// Result of [`find_airfoil_name`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AirfoilNameMatch<'a> {
    Found(&'a str),
    /// Names that differ only in spaces, punctuation or an addition such as "(8%)". The best comes
    /// first, the user has to choose. Can be empty.
    Similar(Vec<&'a str>),
}

/// Looks up an airfoil name from an old model file.
///
/// Upper and lower case do not matter, because the old Liftoff used the name as a file name on
/// Windows. Neither do spaces at the ends, because some old names end with one.
pub fn find_airfoil_name<'a>(name: &str, available: &[&'a str]) -> AirfoilNameMatch<'a> {
    let name = name.trim();
    let exact = available.iter().find(|a| **a == name);
    let lowercase = name.to_lowercase();
    if let Some(found) = exact.or_else(|| available.iter().find(|a| a.to_lowercase() == lowercase))
    {
        return AirfoilNameMatch::Found(found);
    }
    let wanted = letters_and_digits(name);
    let mut similar: Vec<&str> = available
        .iter()
        .copied()
        .filter(|a| starts_with_name(a, &wanted))
        .collect();
    similar.sort_by_key(|a| (a.len(), *a));
    AirfoilNameMatch::Similar(similar)
}

/// True for "S4083 (8%)" and "s4083", but not for "S40831".
fn starts_with_name(candidate: &str, wanted: &str) -> bool {
    let candidate = candidate.to_lowercase();
    let mut rest = candidate.chars();
    for expected in wanted.chars() {
        if rest.find(|c| c.is_alphanumeric()) != Some(expected) {
            return false;
        }
    }
    !wanted.is_empty() && !rest.next().is_some_and(char::is_alphanumeric)
}

pub(crate) fn letters_and_digits(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}
