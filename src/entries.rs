use crate::cmux::Workspace;
use crate::scanner::Project;

pub enum Entry {
    Workspace(Workspace),
    Project(Project),
}

impl Entry {
    /// Text used for fuzzy matching and display
    pub fn display_text(&self) -> &str {
        match self {
            Entry::Workspace(ws) => &ws.title,
            Entry::Project(proj) => &proj.name,
        }
    }

}

pub fn build(mut workspaces: Vec<Workspace>, projects: Vec<Project>) -> Vec<Entry> {
    // Sort workspaces: current first, then by title
    workspaces.sort_by(|a, b| {
        b.is_current
            .cmp(&a.is_current)
            .then_with(|| a.title.cmp(&b.title))
    });

    let mut entries: Vec<Entry> = workspaces.into_iter().map(Entry::Workspace).collect();
    // Projects are already sorted by scanner
    entries.extend(projects.into_iter().map(Entry::Project));
    entries
}
