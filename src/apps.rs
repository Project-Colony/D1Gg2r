//! The applications of the desktop: what the menus call a program, and its icon.
//!
//! Linux only, from the `.desktop` files. Elsewhere the catalog is empty and
//! the window draws the first letter of the program instead.

use iced::widget::{image, svg};
use std::collections::HashMap;

#[derive(Clone, Debug)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub enum Icon {
    Raster(image::Handle),
    Vector(svg::Handle),
}

#[derive(Clone, Debug)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct AppEntry {
    pub name: String,
    pub icon: Option<Icon>,
}

/// The applications, by the file name of the program they start.
#[derive(Clone, Debug, Default)]
pub struct Catalog(HashMap<String, AppEntry>);

impl Catalog {
    pub fn get(&self, program: &str) -> Option<&AppEntry> {
        self.0.get(program)
    }

    #[cfg(test)]
    pub fn with(program: &str, name: &str) -> Self {
        let entry = AppEntry {
            name: name.into(),
            icon: None,
        };
        Self(HashMap::from([(program.to_string(), entry)]))
    }

    #[cfg(not(target_os = "linux"))]
    pub fn load() -> Self {
        Self::default()
    }

    #[cfg(target_os = "linux")]
    pub fn load() -> Self {
        let data = linux::data_dirs();
        let icons = linux::Icons::new(&data);
        let mut found = HashMap::new();
        for dir in &data {
            let Ok(entries) = std::fs::read_dir(dir.join("applications")) else {
                continue;
            };
            for path in entries.flatten().map(|e| e.path()) {
                if path.extension().is_none_or(|e| e != "desktop") {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let Some(entry) = linux::parse(&text) else {
                    continue;
                };
                // The first folder wins, as in the menus: the user's own comes
                // before the system's. An entry the menus hide, a handler of
                // links for example, only counts when there is no other.
                let known: Option<&(bool, AppEntry)> = found.get(&entry.program);
                if known.is_none_or(|(shown, _)| entry.shown && !shown) {
                    let app = AppEntry {
                        name: entry.name,
                        icon: entry.icon.and_then(|icon| icons.find(&icon)),
                    };
                    found.insert(entry.program, (entry.shown, app));
                }
            }
        }
        Self(found.into_iter().map(|(k, (_, app))| (k, app)).collect())
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::Icon;
    use std::path::{Path, PathBuf};

    pub struct Entry {
        pub program: String,
        pub name: String,
        pub icon: Option<String>,
        /// Shown in the menus.
        pub shown: bool,
    }

    /// Where the menus look, the user's folder first.
    pub fn data_dirs() -> Vec<PathBuf> {
        let system = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
        let mut dirs: Vec<PathBuf> = dirs::data_dir().into_iter().collect();
        if let Some(home) = dirs::data_dir() {
            dirs.push(home.join("flatpak/exports/share"));
        }
        dirs.extend(
            system
                .split(':')
                .filter(|d| !d.is_empty())
                .map(PathBuf::from),
        );
        for dir in [
            "/usr/local/share",
            "/usr/share",
            "/var/lib/flatpak/exports/share",
            "/var/lib/snapd/desktop",
        ] {
            dirs.push(dir.into());
        }
        let mut seen = std::collections::HashSet::new();
        dirs.retain(|d| seen.insert(d.clone()));
        dirs
    }

    /// The main section of a `.desktop` file that starts a program.
    pub fn parse(text: &str) -> Option<Entry> {
        let mut section = false;
        let (mut name, mut exec, mut icon, mut shown) = (None, None, None, true);
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                if section {
                    break;
                }
                section = line == "[Desktop Entry]";
            } else if section {
                match line.split_once('=').map(|(k, v)| (k.trim(), v.trim())) {
                    Some(("Name", v)) => name = Some(v.to_string()),
                    Some(("Exec", v)) => exec = Some(v.to_string()),
                    Some(("Icon", v)) if !v.is_empty() => icon = Some(v.to_string()),
                    Some(("NoDisplay" | "Hidden", v)) => shown = v != "true",
                    Some(("Type", v)) if v != "Application" => return None,
                    _ => {}
                }
            }
        }
        Some(Entry {
            program: program(&exec?)?,
            name: name?,
            icon,
            shown,
        })
    }

    /// `firefox` from `/usr/bin/env VAR=x "/usr/lib/firefox/firefox" %u`.
    fn program(exec: &str) -> Option<String> {
        exec.split_whitespace()
            .map(|word| word.trim_matches('"'))
            .filter(|word| !word.contains('='))
            .filter_map(|word| Path::new(word).file_name()?.to_str())
            .find(|word| *word != "env")
            .map(str::to_string)
    }

    pub struct Icons {
        folders: Vec<PathBuf>,
        pixmaps: Vec<PathBuf>,
    }

    impl Icons {
        pub fn new(data: &[PathBuf]) -> Self {
            const SIZES: [&str; 8] = ["64", "48", "96", "128", "256", "32", "512", "1024"];
            let mut bases: Vec<PathBuf> = dirs::home_dir()
                .map(|h| h.join(".icons"))
                .into_iter()
                .collect();
            bases.extend(data.iter().map(|d| d.join("icons")));
            let mut folders = Vec::new();
            for theme in themes() {
                for base in &bases {
                    let theme = base.join(&theme);
                    if !theme.is_dir() {
                        continue;
                    }
                    // Both layouts in use: hicolor's and that of Breeze or Papirus.
                    folders.push(theme.join("scalable/apps"));
                    folders.push(theme.join("apps/scalable"));
                    for size in SIZES {
                        folders.push(theme.join(format!("{size}x{size}/apps")));
                        folders.push(theme.join(format!("apps/{size}")));
                    }
                }
            }
            folders.retain(|f| f.is_dir());
            Self {
                folders,
                pixmaps: data.iter().map(|d| d.join("pixmaps")).collect(),
            }
        }

        pub fn find(&self, icon: &str) -> Option<Icon> {
            let path = Path::new(icon);
            if path.is_absolute() {
                return load(path);
            }
            self.folders
                .iter()
                .chain(&self.pixmaps)
                .flat_map(|dir| ["svg", "png"].map(|ext| dir.join(format!("{icon}.{ext}"))))
                .find_map(|file| load(&file))
        }
    }

    /// The theme the desktop uses, then the one every application installs into.
    fn themes() -> Vec<String> {
        let chosen = ["gtk-4.0", "gtk-3.0"].iter().find_map(|gtk| {
            let file = dirs::config_dir()?.join(gtk).join("settings.ini");
            let text = std::fs::read_to_string(file).ok()?;
            let line = text
                .lines()
                .find(|l| l.trim_start().starts_with("gtk-icon-theme-name"))?;
            Some(line.split_once('=')?.1.trim().trim_matches('"').to_string())
        });
        let mut themes: Vec<String> = chosen.into_iter().collect();
        themes.push("hicolor".into());
        themes
    }

    fn load(file: &Path) -> Option<Icon> {
        if !file.is_file() {
            return None;
        }
        match file.extension()?.to_str()? {
            "svg" => Some(Icon::Vector(iced::widget::svg::Handle::from_path(file))),
            "png" => Some(Icon::Raster(iced::widget::image::Handle::from_path(file))),
            _ => None,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_program_is_found_behind_env_and_quotes() {
            for (exec, name) in [
                ("firefox %u", "firefox"),
                (
                    "/usr/bin/env MOZ=1 \"/usr/lib/firefox/firefox\" %u",
                    "firefox",
                ),
                ("GDK_BACKEND=x11 /opt/app/run --flag=1", "run"),
            ] {
                assert_eq!(program(exec).as_deref(), Some(name), "{exec}");
            }
            assert_eq!(program("env A=b"), None);
        }

        #[test]
        fn only_the_main_section_counts() {
            let text = "[Desktop Entry]\nType=Application\nName=Files\nExec=files %U\nIcon=files\n\
                        [Desktop Action new]\nName=New window\nExec=other\n";
            let entry = parse(text).unwrap();
            assert_eq!(
                (entry.program.as_str(), entry.name.as_str()),
                ("files", "Files")
            );
            assert!(parse("[Desktop Entry]\nType=Link\nName=x\nExec=y").is_none());
        }
    }
}
