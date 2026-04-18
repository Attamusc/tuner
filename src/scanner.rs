use std::path::{Path, PathBuf};

pub struct Project {
    pub name: String,
    pub path: PathBuf,
}

pub fn scan(scan_paths: &[PathBuf], max_depth: usize, project_markers: &[String]) -> Vec<Project> {
    let mut projects = Vec::new();
    for scan_root in scan_paths {
        if !scan_root.is_dir() {
            continue;
        }
        scan_recursive(
            scan_root,
            scan_root,
            1,
            max_depth,
            project_markers,
            &mut projects,
        );
    }
    projects.sort_by(|a, b| a.name.cmp(&b.name));
    projects
}

fn scan_recursive(
    scan_root: &Path,
    dir: &Path,
    depth: usize,
    max_depth: usize,
    markers: &[String],
    projects: &mut Vec<Project>,
) {
    if depth > max_depth {
        return;
    }
    for child in read_visible_dirs(dir) {
        if is_project(&child, markers) {
            let name = child
                .strip_prefix(scan_root)
                .unwrap_or(&child)
                .to_string_lossy()
                .to_string();
            projects.push(Project { name, path: child });
        } else {
            scan_recursive(scan_root, &child, depth + 1, max_depth, markers, projects);
        }
    }
}

fn read_visible_dirs(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.file_type().map(|ft| ft.is_dir()).unwrap_or(false)
                && !e.file_name().to_string_lossy().starts_with('.')
        })
        .map(|e| e.path())
        .collect()
}

fn is_project(dir: &Path, markers: &[String]) -> bool {
    markers.iter().any(|m| dir.join(m).exists())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn discovers_projects_at_depth_2() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let markers = vec![".git".to_string(), ".jj".to_string()];

        fs::create_dir_all(root.join("org/project-a/.git")).unwrap();
        fs::create_dir_all(root.join("org/project-b/.jj")).unwrap();
        fs::create_dir_all(root.join("org/not-a-project")).unwrap();

        let projects = scan(&[root.to_path_buf()], 3, &markers);
        assert_eq!(projects.len(), 2);
        assert_eq!(projects[0].name, "org/project-a");
        assert_eq!(projects[1].name, "org/project-b");
    }

    #[test]
    fn skips_hidden_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let markers = vec![".git".to_string()];
        fs::create_dir_all(root.join(".hidden/project/.git")).unwrap();

        let projects = scan(&[root.to_path_buf()], 3, &markers);
        assert_eq!(projects.len(), 0);
    }

    #[test]
    fn discovers_projects_at_depth_3() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let markers = vec![".git".to_string()];

        fs::create_dir_all(root.join("host/org/repo/.git")).unwrap();

        let projects = scan(&[root.to_path_buf()], 3, &markers);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].name, "host/org/repo");
    }

    #[test]
    fn respects_max_depth() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let markers = vec![".git".to_string()];

        fs::create_dir_all(root.join("a/b/c/.git")).unwrap();

        // Depth 2 should miss it
        let projects = scan(&[root.to_path_buf()], 2, &markers);
        assert_eq!(projects.len(), 0);

        // Depth 3 should find it
        let projects = scan(&[root.to_path_buf()], 3, &markers);
        assert_eq!(projects.len(), 1);
    }

    #[test]
    fn custom_project_markers() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let markers = vec!["Cargo.toml".to_string()];

        fs::create_dir_all(root.join("org/myproject")).unwrap();
        fs::write(root.join("org/myproject/Cargo.toml"), "").unwrap();

        let projects = scan(&[root.to_path_buf()], 3, &markers);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].name, "org/myproject");
    }

    #[test]
    fn stops_descending_at_project() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let markers = vec![".git".to_string()];

        // Parent is a project, child also has .git — should only find the parent
        fs::create_dir_all(root.join("org/parent/.git")).unwrap();
        fs::create_dir_all(root.join("org/parent/child/.git")).unwrap();

        let projects = scan(&[root.to_path_buf()], 4, &markers);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].name, "org/parent");
    }
}
