//! The system's own icons for the files shown: a program's, an app's, a
//! desktop entry's, and otherwise the icon of each kind of file, as the
//! system's file manager shows them. Read by workers, kept for as long as
//! Files runs, so a folder of one kind of file costs one look-up.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use neo::{Image, Proxy};

/// The side, in pixels, of the icons read for the grid and for the lists:
/// twice the size they are drawn at, so they stay sharp on dense screens.
pub const GRID_SIDE: u32 = 128;
pub const LIST_SIDE: u32 = 40;

/// An icon asked for, by its key and side.
#[derive(Clone, Debug, PartialEq)]
pub enum Icon {
    /// Asked for; a worker has not answered yet.
    Loading,
    Ready(Image),
    /// The system has none: the file's glyph stands in.
    None,
}

/// What a worker is asked: the key and side the answer is kept under, the
/// file to read it from, and the folder visit it was asked in.
type Job = (String, u32, PathBuf, u64);

/// The icons read so far, and the workers that read more.
#[derive(Default)]
pub struct Icons {
    kept: HashMap<(String, u32), Icon>,
    queue: Option<Sender<Job>>,
    /// Counts folder visits: an icon that is a file's own, asked for in a
    /// folder no longer shown, is not read.
    visit: Arc<AtomicU64>,
}

impl Icons {
    /// Starts the workers, which answer with `answer(key, side, icon)`.
    pub fn start<M: Send + 'static>(&mut self, proxy: Proxy<M>, answer: fn(String, u32, Option<Image>) -> M) {
        let (tx, rx) = std::sync::mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        // Two, so one slow file (a program on a network drive) does not
        // hold up the rest.
        for _ in 0..2 {
            let (rx, proxy, visit) = (rx.clone(), proxy.clone(), self.visit.clone());
            std::thread::spawn(move || {
                loop {
                    let job = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
                    let Ok((key, side, path, asked_in)) = job else { return };
                    if key.starts_with("path:") && visit.load(Ordering::Relaxed) != asked_in {
                        continue;
                    }
                    let icon = neo_desktop::icons::of_file(&path, side as usize);
                    if !proxy.send(answer(key, side, icon)) {
                        return;
                    }
                }
            });
        }
        self.queue = Some(tx);
    }

    /// The icon for the file at `path`, `side` pixels square, if it has been read.
    pub fn get(&self, path: &Path, is_dir: bool, side: u32) -> Option<&Image> {
        match self.kept.get(&(neo_desktop::icons::key(path, is_dir), side)) {
            Some(Icon::Ready(image)) => Some(image),
            _ => None,
        }
    }

    /// Asks for the icon of the file at `path`, unless it has been asked for.
    /// With no workers (tests, pictures made headlessly) nothing is asked.
    pub fn want(&mut self, path: &Path, is_dir: bool, side: u32) {
        let Some(queue) = &self.queue else { return };
        let key = neo_desktop::icons::key(path, is_dir);
        if self.kept.contains_key(&(key.clone(), side)) {
            return;
        }
        self.kept.insert((key.clone(), side), Icon::Loading);
        let _ = queue.send((key, side, path.to_path_buf(), self.visit.load(Ordering::Relaxed)));
    }

    /// A worker's answer.
    pub fn answer(&mut self, key: String, side: u32, icon: Option<Image>) {
        if let Some(slot) = self.kept.get_mut(&(key, side)) {
            *slot = icon.map_or(Icon::None, Icon::Ready);
        }
    }

    /// Another folder is shown: the icons that were files' own there are
    /// let go, and those still waiting are not read. Kinds' icons are kept.
    pub fn moved(&mut self) {
        self.visit.fetch_add(1, Ordering::Relaxed);
        // A kind the system had no icon for is asked again: the file it
        // was read from may have been one it couldn't read just then.
        self.kept.retain(|(key, _), icon| !key.starts_with("path:") && *icon != Icon::None);
    }

    /// Whether every icon asked for has been answered.
    pub fn settled(&self) -> bool {
        self.kept.values().all(|i| *i != Icon::Loading)
    }

    #[cfg(test)]
    pub fn with_queue(&mut self) -> std::sync::mpsc::Receiver<Job> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.queue = Some(tx);
        rx
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_of_one_kind_are_looked_up_once() {
        let mut icons = Icons::default();
        let asked = icons.with_queue();
        let dir = std::env::temp_dir();
        icons.want(&dir.join("a.txt"), false, LIST_SIDE);
        icons.want(&dir.join("b.txt"), false, LIST_SIDE);
        icons.want(&dir.join("c.TXT"), false, LIST_SIDE);
        icons.want(&dir.join("c.txt"), false, GRID_SIDE);
        let jobs: Vec<Job> = asked.try_iter().collect();
        assert_eq!(jobs.len(), 2, "one a size: {jobs:?}");
        assert!(!icons.settled());
    }

    #[test]
    fn an_answer_is_kept_and_a_folder_change_lets_go_of_files_own_icons() {
        let mut icons = Icons::default();
        let _asked = icons.with_queue();
        let dir = std::env::temp_dir();
        let (text, folder) = (dir.join("a.txt"), neo_desktop::fs::home_dir());
        icons.want(&text, false, LIST_SIDE);
        icons.want(&folder, true, LIST_SIDE);
        let image = Image::new(1, 1, vec![1, 2, 3, 255]);
        icons.answer(neo_desktop::icons::key(&text, false), LIST_SIDE, Some(image.clone()));
        icons.answer(neo_desktop::icons::key(&folder, true), LIST_SIDE, None);
        assert!(icons.settled());
        assert_eq!(icons.get(&text, false, LIST_SIDE), Some(&image));
        assert_eq!(icons.get(&dir.join("other.txt"), false, LIST_SIDE), Some(&image), "any file of that kind");
        assert_eq!(icons.get(&folder, true, LIST_SIDE), None, "none: the glyph stands in");
        icons.moved();
        assert_eq!(icons.get(&text, false, LIST_SIDE), Some(&image), "kinds' icons are kept");
        assert!(!icons.kept.contains_key(&(neo_desktop::icons::key(&folder, true), LIST_SIDE)), "a kind with none is asked again");
        // An answer for something no longer wanted is dropped.
        icons.answer("path:/gone".into(), LIST_SIDE, Some(image));
        assert!(!icons.kept.contains_key(&("path:/gone".to_owned(), LIST_SIDE)));
    }
}
