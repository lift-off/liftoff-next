//! Reads text files that look like the INI files of Windows.

pub(crate) struct IniSection<'a> {
    pub name: &'a str,
    values: Vec<(&'a str, &'a str)>,
}

impl<'a> IniSection<'a> {
    pub fn value(&self, key: &str) -> Option<&'a str> {
        let mut values = self.values.iter();
        let found = values.find(|(name, _)| name.eq_ignore_ascii_case(key));
        found.map(|(_, value)| *value)
    }
}

pub(crate) fn ini_sections(text: &str) -> Vec<IniSection<'_>> {
    let mut sections: Vec<IniSection> = Vec::new();
    for line in text.lines().map(str::trim) {
        let title = line.strip_prefix('[').and_then(|l| l.strip_suffix(']'));
        if let Some(name) = title {
            sections.push(IniSection {
                name,
                values: Vec::new(),
            });
        } else if let (Some(section), Some((key, value))) =
            (sections.last_mut(), line.split_once('='))
        {
            section.values.push((key.trim(), value.trim()));
        }
    }
    sections
}
