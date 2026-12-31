//! Processes put together the way a person thinks of them: one line for
//! Firefox, whatever number of processes it runs.

use crate::apps::Catalog;
use crate::message::{ProcessKind, ProcessSort};
use crate::metrics::ProcessInfo;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Programs that only run another one: each script is a program of its own.
const RUNNERS: [&str; 9] = [
    "python", "python3", "node", "bash", "sh", "zsh", "java", "electron", "perl",
];

#[derive(Debug, Clone)]
pub struct Group<'a> {
    pub key: String,
    /// What the menus call it, else the name of the process.
    pub title: String,
    /// The name to look the icon up with.
    pub program: String,
    pub kind: ProcessKind,
    pub members: Vec<&'a ProcessInfo>,
    pub cpu: f32,
    pub memory: u64,
    pub read: u64,
    pub write: u64,
}

fn file_name(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
}

/// The file a process runs, as it tells it.
fn file(process: &ProcessInfo) -> Option<&str> {
    let first = || process.cmd.first().filter(|c| c.starts_with('/'));
    match &process.exe {
        Some(exe) => Some(exe),
        None => first()?.split(' ').next(),
    }
}

/// The application that started a process which hides its file, as the tabs of a
/// browser do.
fn opener<'a>(
    process: &'a ProcessInfo,
    all: &HashMap<u32, &'a ProcessInfo>,
    apps: &Catalog,
) -> Option<&'a str> {
    let mut parent = *all.get(&process.parent_pid?)?;
    for _ in 0..8 {
        if parent.uid != process.uid {
            return None;
        }
        if let Some(file) = file(parent) {
            return apps.get(file_name(file)).map(|_| file);
        }
        parent = all.get(&parent.parent_pid?)?;
    }
    None
}

/// What tells one program from another, and the name of its file.
fn identity(
    process: &ProcessInfo,
    all: &HashMap<u32, &ProcessInfo>,
    apps: &Catalog,
) -> (String, String) {
    let Some(file) = file(process) else {
        return match opener(process, all, apps) {
            Some(file) => (file.to_string(), file_name(file).to_string()),
            None => (process.name.clone(), process.name.clone()),
        };
    };
    let program = file_name(file).to_string();
    let base = program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    // `python3 -c "..."` runs a text and not a script.
    let first = process.cmd.get(1..).unwrap_or_default();
    let inline = first.iter().any(|a| a == "-c" || a == "-e");
    if RUNNERS.contains(&base) && !inline {
        if let Some(script) = first.iter().find(|a| !a.starts_with('-')) {
            return (format!("{file} {script}"), file_name(script).to_string());
        }
    }
    (file.to_string(), program)
}

/// `me` owns the user's processes; every other owner is the system.
pub fn group<'a>(processes: &'a [ProcessInfo], apps: &Catalog, me: u32) -> Vec<Group<'a>> {
    let all: HashMap<u32, &ProcessInfo> = processes.iter().map(|p| (p.pid, p)).collect();
    let mut places: HashMap<(String, bool), usize> = HashMap::new();
    let mut groups: Vec<Group<'a>> = Vec::new();
    for process in processes {
        let (key, program) = identity(process, &all, apps);
        let mine = process.uid == me;
        let place = *places.entry((key.clone(), mine)).or_insert_with(|| {
            let app = apps.get(&program).filter(|_| mine);
            groups.push(Group {
                key: format!("{key}{}", if mine { "" } else { "@" }),
                title: match app {
                    Some(app) => app.name.clone(),
                    None => program.trim_end_matches(".exe").to_string(),
                },
                kind: match (mine, app.is_some() || process.is_desktop_app) {
                    (false, _) => ProcessKind::System,
                    (true, true) => ProcessKind::Apps,
                    (true, false) => ProcessKind::Background,
                },
                program,
                members: Vec::new(),
                cpu: 0.0,
                memory: 0,
                read: 0,
                write: 0,
            });
            groups.len() - 1
        });
        let group = &mut groups[place];
        group.members.push(process);
        group.cpu += process.cpu_usage;
        group.memory += process.memory_bytes;
        group.read += process.disk_read;
        group.write += process.disk_write;
    }
    groups
}

impl Group<'_> {
    /// The processes to end so that the whole group ends: those the others
    /// were started by.
    pub fn roots(&self) -> Vec<u32> {
        let inside: HashSet<u32> = self.members.iter().map(|m| m.pid).collect();
        self.members
            .iter()
            .filter(|m| m.parent_pid.is_none_or(|parent| !inside.contains(&parent)))
            .map(|m| m.pid)
            .collect()
    }

    pub fn matches(&self, needle: &str) -> bool {
        self.title.to_lowercase().contains(needle)
            || self.members.iter().any(|m| {
                m.name.to_lowercase().contains(needle)
                    || m.pid.to_string() == needle
                    || m.cmd.iter().any(|c| c.to_lowercase().contains(needle))
            })
    }
}

pub fn sort(groups: &mut [Group<'_>], by: ProcessSort, ascending: bool) {
    groups.sort_by(|a, b| {
        let order = match by {
            ProcessSort::Pid => a.roots().first().cmp(&b.roots().first()),
            ProcessSort::Name => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
            ProcessSort::Cpu => a.cpu.total_cmp(&b.cpu),
            ProcessSort::Memory => a.memory.cmp(&b.memory),
            ProcessSort::Read => a.read.cmp(&b.read),
            ProcessSort::Write => a.write.cmp(&b.write),
        };
        let order = if ascending { order } else { order.reverse() };
        order.then_with(|| a.title.cmp(&b.title))
    });
    for group in groups {
        group.members.sort_by(|a, b| {
            let order = match by {
                ProcessSort::Pid | ProcessSort::Name => a.pid.cmp(&b.pid),
                ProcessSort::Cpu => a.cpu_usage.total_cmp(&b.cpu_usage),
                ProcessSort::Memory => a.memory_bytes.cmp(&b.memory_bytes),
                ProcessSort::Read => a.disk_read.cmp(&b.disk_read),
                ProcessSort::Write => a.disk_write.cmp(&b.disk_write),
            };
            if ascending {
                order
            } else {
                order.reverse()
            }
        });
    }
}

/// Puts the groups back in the order of `keys`, the ones it does not know last.
/// The list keeps still under the pointer that way.
pub fn hold(groups: &mut [Group<'_>], keys: &[String]) {
    let places: HashMap<&str, usize> = keys.iter().map(String::as_str).zip(0..).collect();
    groups.sort_by_key(|g| places.get(g.key.as_str()).copied().unwrap_or(usize::MAX));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(pid: u32, parent: u32, exe: &str, cmd: &[&str], uid: u32) -> ProcessInfo {
        ProcessInfo {
            pid,
            parent_pid: Some(parent),
            name: file_name(exe).into(),
            exe: Some(exe.into()),
            cmd: cmd.iter().map(|c| c.to_string()).collect(),
            cpu_usage: 1.0,
            memory_bytes: 100,
            virtual_memory_bytes: 0,
            uid,
            is_desktop_app: false,
            thread_count: 1,
            status: 'S',
            disk_read: 1,
            disk_write: 2,
        }
    }

    #[test]
    fn a_program_is_one_line_and_ends_by_its_first_process() {
        let all = [
            process(10, 1, "/usr/lib/firefox/firefox", &["firefox"], 1000),
            process(
                11,
                10,
                "/usr/lib/firefox/firefox",
                &["firefox", "-tab"],
                1000,
            ),
            process(
                12,
                11,
                "/usr/lib/firefox/firefox",
                &["firefox", "-tab"],
                1000,
            ),
            process(20, 1, "/usr/bin/nginx", &["nginx"], 0),
        ];
        let groups = group(&all, &Catalog::default(), 1000);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].members.len(), 3);
        assert_eq!(groups[0].memory, 300);
        assert_eq!(groups[0].roots(), [10]);
        assert_eq!(groups[0].kind, ProcessKind::Background);
        assert_eq!(groups[1].kind, ProcessKind::System);
    }

    #[test]
    fn two_scripts_of_one_interpreter_are_two_programs() {
        let all = [
            process(
                1,
                0,
                "/usr/bin/python3.14",
                &["python3", "-I", "/a/one.py"],
                1000,
            ),
            process(2, 0, "/usr/bin/python3.14", &["python3", "/a/two.py"], 1000),
        ];
        let titles: Vec<String> = group(&all, &Catalog::default(), 1000)
            .into_iter()
            .map(|g| g.title)
            .collect();
        assert_eq!(titles, ["one.py", "two.py"]);
    }

    #[test]
    fn the_same_program_of_the_system_stays_apart() {
        let all = [
            process(1, 0, "/usr/bin/Hyprland", &["Hyprland"], 1000),
            process(2, 0, "/usr/bin/Hyprland", &["Hyprland"], 0),
        ];
        assert_eq!(group(&all, &Catalog::default(), 1000).len(), 2);
    }

    #[test]
    fn the_tabs_of_a_browser_belong_to_it() {
        let hidden = |pid, parent, cmd: &str| {
            let mut process = process(pid, parent, "x", &[cmd], 1000);
            process.name = cmd.into();
            process.exe = None;
            process
        };
        let all = [
            process(10, 1, "/usr/lib/firefox/firefox", &["firefox"], 1000),
            hidden(11, 10, "Isolated Web Co"),
            hidden(12, 11, "/usr/lib/firefox/firefox -contentproc"),
            process(20, 1, "/usr/bin/bash", &["bash"], 1000),
            hidden(21, 20, "sleep"),
        ];
        let apps = Catalog::with("firefox", "Firefox");
        let titles: Vec<(String, usize)> = group(&all, &apps, 1000)
            .into_iter()
            .map(|g| (g.title, g.members.len()))
            .collect();
        let line = |title: &str, count| (title.to_string(), count);
        assert_eq!(
            titles,
            [line("Firefox", 3), line("bash", 1), line("sleep", 1)]
        );
    }

    #[test]
    fn a_text_given_to_an_interpreter_is_no_name() {
        let all = [process(
            1,
            0,
            "/usr/bin/python3",
            &["python3", "-c", "import sys\nx"],
            1000,
        )];
        assert_eq!(group(&all, &Catalog::default(), 1000)[0].title, "python3");
    }

    #[test]
    fn a_held_list_keeps_its_order() {
        let all = [
            process(1, 0, "/a", &[], 1000),
            process(2, 0, "/b", &[], 1000),
            process(3, 0, "/c", &[], 1000),
        ];
        let mut groups = group(&all, &Catalog::default(), 1000);
        hold(&mut groups, &["/b".into(), "/a".into()]);
        let keys: Vec<&str> = groups.iter().map(|g| g.key.as_str()).collect();
        assert_eq!(keys, ["/b", "/a", "/c"]);
    }
}
