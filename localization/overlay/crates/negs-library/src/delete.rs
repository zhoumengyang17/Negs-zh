//! What a delete does, and the question before it (`DeletePlan` in
//! `Delete.swift`). A photograph goes to the bin with its sidecar, and a
//! RAW with its camera JPEG, only with all its duplicates. Otherwise what
//! is chosen leaves the sidecar and the file stays: a duplicate, or the
//! photograph itself, whose first duplicate left then takes its place.

use crate::item::Item;
use crate::sidecar;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

/// Where deleted files go. The platform's own bin (the Recycle Bin, the
/// Trash, the freedesktop trash); `FolderBin` for tests.
pub trait Bin {
    /// What the platform calls it, for the alert and the Undo menu
    /// ("Trash", "Recycle Bin").
    fn name(&self) -> &str {
        "Trash"
    }
    /// Whether `folder`'s volume has a bin. Without one, a delete is permanent.
    fn available(&self, folder: &Path) -> bool;
    /// Moves `file` to the bin and returns where it went, for Undo.
    fn trash(&mut self, file: &Path) -> io::Result<PathBuf>;
    /// Puts a file back from where `trash` put it.
    fn put_back(&mut self, trashed: &Path, original: &Path) -> io::Result<()>;
    /// Deletes `file` at once: on a volume without a bin.
    fn remove(&mut self, file: &Path) -> io::Result<()> {
        std::fs::remove_file(file)
    }
}

/// A bin that is a folder: files move into it under a unique name.
#[derive(Clone, Debug)]
pub struct FolderBin {
    pub folder: PathBuf,
    count: u64,
}

impl FolderBin {
    pub fn new(folder: impl Into<PathBuf>) -> FolderBin {
        FolderBin { folder: folder.into(), count: 0 }
    }
}

impl Bin for FolderBin {
    fn available(&self, _folder: &Path) -> bool {
        true
    }

    fn trash(&mut self, file: &Path) -> io::Result<PathBuf> {
        std::fs::create_dir_all(&self.folder)?;
        self.count += 1;
        let landed = self.folder.join(format!("{}-{}", self.count, crate::item::file_name(file)));
        std::fs::rename(file, &landed)?;
        Ok(landed)
    }

    fn put_back(&mut self, trashed: &Path, original: &Path) -> io::Result<()> {
        std::fs::rename(trashed, original)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeletePlan {
    /// Everything chosen, in order: what Undo selects again.
    pub items: Vec<Item>,
    /// Photographs whose files go.
    pub files: Vec<PathBuf>,
    /// What leaves the sidecar of a photograph that stays: duplicates, and
    /// photographs whose duplicates don't all go.
    pub duplicates: Vec<Item>,
    /// The duplicates that go with `files`.
    pub following: usize,
    /// The camera JPEGs that go with `files`.
    pub companions: HashMap<PathBuf, PathBuf>,
    /// Each duplicate that becomes its photograph, its photograph removed.
    pub renamed: Vec<(Item, Item)>,
}

/// The alert before a delete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub message: String,
    pub information: String,
    pub button: String,
}

impl DeletePlan {
    /// `duplicates` gives a photograph's duplicates by variant id,
    /// `companion` its camera JPEG.
    pub fn new(chosen: &[Item], duplicates: impl Fn(&Path) -> Vec<String>, companion: impl Fn(&Path) -> Option<PathBuf>) -> DeletePlan {
        let mut seen = HashSet::new();
        let chosen: Vec<Item> = chosen.iter().filter(|i| seen.insert((*i).clone())).cloned().collect();
        // A photograph's file goes only with every one of its duplicates.
        let files: Vec<PathBuf> = chosen
            .iter()
            .filter(|i| i.variant.is_none() && duplicates(&i.photo).iter().all(|id| seen.contains(&Item::duplicate(&i.photo, id.as_str()))))
            .map(|i| i.photo.clone())
            .collect();
        let trashed: HashSet<&PathBuf> = files.iter().collect();
        let removed: Vec<Item> = chosen.iter().filter(|i| !trashed.contains(&i.photo)).cloned().collect();
        let items = chosen.iter().filter(|i| i.variant.is_none() || !trashed.contains(&i.photo)).cloned().collect();
        let following = files.iter().map(|file| duplicates(file).len()).sum();
        let companions = files.iter().filter_map(|file| companion(file).map(|p| (file.clone(), p))).collect();
        let renamed = removed
            .iter()
            .filter(|i| i.variant.is_none())
            .filter_map(|photo| {
                let first = duplicates(&photo.photo).into_iter().find(|id| !seen.contains(&Item::duplicate(&photo.photo, id.as_str())))?;
                Some((Item::duplicate(&photo.photo, first), photo.clone()))
            })
            .collect();
        DeletePlan { items, files, duplicates: removed, following, companions, renamed }
    }

    /// What `item` is called once the plan is done: a duplicate that takes
    /// its photograph's place becomes the photograph.
    pub fn after(&self, item: &Item) -> Item {
        self.renamed.iter().find(|(from, _)| from == item).map(|(_, to)| to.clone()).unwrap_or_else(|| item.clone())
    }

    /// The photographs among `duplicates`, kept for their duplicates.
    fn kept_photographs(&self) -> usize {
        self.duplicates.iter().filter(|i| i.variant.is_none()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The same plan without its files: after a permanent delete, only the
    /// duplicates can come back and go again.
    pub fn without_files(&self) -> DeletePlan {
        DeletePlan {
            items: self.duplicates.clone(),
            files: Vec::new(),
            duplicates: self.duplicates.clone(),
            following: 0,
            companions: HashMap::new(),
            renamed: self.renamed.clone(),
        }
    }

    /// The platform's own name for its bin, in Chinese.
    fn bin_label(bin: &str) -> &str {
        match bin {
            "Recycle Bin" => "回收站",
            "Trash" => "废纸篓",
            other => other,
        }
    }

    /// The Undo menu's name for it. `bin` is what the platform calls it
    /// ("Trash", "Recycle Bin").
    pub fn action_name(&self, bin: &str) -> String {
        let bin = Self::bin_label(bin);
        if !self.files.is_empty() {
            format!("移到{bin}")
        } else if self.kept_photographs() > 0 {
            "移除照片".into()
        } else {
            "移除副本".into()
        }
    }

    /// The files that go for a photograph: itself, its sidecar, and its
    /// camera JPEG with that one's sidecar, those that exist.
    pub fn files_of(&self, photo: &Path) -> Vec<PathBuf> {
        let mut out = vec![photo.to_path_buf()];
        let sidecar = sidecar::sidecar_path(photo);
        if sidecar.exists() {
            out.push(sidecar);
        }
        if let Some(picture) = self.companions.get(photo) {
            for file in [picture.clone(), sidecar::sidecar_path(picture)] {
                if file.exists() {
                    out.push(file);
                }
            }
        }
        out
    }

    /// The alert before it, in Simplified Chinese. A single photograph is
    /// named rather than counted. `name` gives an item's name in the strip.
    /// `bin` is what the platform calls it ("Trash", "Recycle Bin").
    pub fn question(&self, name: impl Fn(&Item) -> String, permanent: bool, bin: &str) -> Question {
        let bin = Self::bin_label(bin);
        let photos = self.files.len();
        let copies = self.duplicates.len();
        let following = self.following;
        let count = |n: usize, noun: &str| format!("{n} {noun}");
        let with = if following == 0 {
            String::new()
        } else if photos == 1 {
            if following == 1 { "，连同它的 1 个副本".into() } else { format!("，连同它的 {following} 个副本") }
        } else {
            format!("，连同{}", count(following, "个副本"))
        };
        let files_go = match (self.companions.is_empty(), photos == 1) {
            (true, true) => "照片的文件及其 Negs 评分和编辑",
            (true, false) => "这些照片的文件及其 Negs 评分和编辑",
            (false, true) => "照片的文件、相机 JPEG 及其 Negs 评分和编辑",
            (false, false) => "这些照片的文件、相机 JPEG 及其 Negs 评分和编辑",
        };
        let kept = self.kept_photographs();
        let copies_go = match (kept, copies) {
            (0, 1) => "副本的评分和编辑会从其 .negs 文件中移除，照片本身保留。".to_string(),
            (0, _) => "副本的评分和编辑会从各自的 .negs 文件中移除，照片本身保留。".to_string(),
            (_, 1) => match self.renamed.first() {
                Some((next, _)) => format!("它的评分和编辑会从其 .negs 文件中移除；文件保留，并由它的副本“{}”顶替。", name(next)),
                None => "它的评分和编辑会从其 .negs 文件中移除；文件为其副本而保留。".to_string(),
            },
            _ => "它们的评分和编辑会从各自的 .negs 文件中移除；文件保留，剩下的第一个副本会顶替每张照片的位置。".to_string(),
        };
        // What leaves the sidecars, counted: "1 张照片和 2 个副本".
        let removals = match (kept, copies - kept) {
            (0, d) => count(d, "个副本"),
            (k, 0) => count(k, "张照片"),
            (k, d) => format!("{}和 {}", count(k, "张照片"), count(d, "个副本")),
        };
        if photos == 0 {
            let message = match (copies, kept) {
                (1, 0) => format!("要移除副本“{}”吗？", name(&self.duplicates[0])),
                (1, _) => format!("要移除“{}”吗？", name(&self.duplicates[0])),
                (_, 0) => format!("要移除 {copies} 个副本吗？"),
                _ => format!("要移除 {removals}吗？"),
            };
            return Question {
                message,
                information: format!("{copies_go}可以用“撤销”把{}恢复。", if copies == 1 { "它" } else { "它们" }),
                button: "移除".into(),
            };
        }
        let what = if photos == 1 && copies == 0 { format!("“{}”", name(&Item::photo(&self.files[0]))) } else { count(photos, "张照片") };
        let and_copies = if copies == 0 { String::new() } else { format!("，并移除 {removals}") };
        let subject = if what.starts_with('“') { what.clone() } else { format!(" {what}") };
        if permanent {
            let back = if copies == 0 { "" } else { "这些副本可以用“撤销”恢复。" };
            let also = if copies == 0 { String::new() } else { copies_go.clone() };
            return Question {
                message: format!("要永久删除{subject}{and_copies}吗？"),
                information: format!("此卷没有{bin}，因此{files_go}会被立即删除{with}。此操作无法撤销。{also}{back}"),
                button: "删除".into(),
            };
        }
        let back = format!("可以用“撤销”或从{bin}中恢复。");
        let also = if copies == 0 { String::new() } else { copies_go.clone() };
        Question {
            message: format!("要把{subject}移到{bin}{and_copies}吗？"),
            information: format!("{files_go}会被移到{bin}{with}。{also}{back}"),
            button: if copies == 0 { format!("移到{bin}") } else { "删除".into() },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_and_their_questions() {
        let a = Item::photo("/p/a.CR3");
        let a2 = Item::duplicate("/p/a.CR3", "d1");
        let a3 = Item::duplicate("/p/a.CR3", "d3");
        let b2 = Item::duplicate("/p/b.CR3", "d2");
        let ids = |p: &Path| if p == Path::new("/p/a.CR3") { vec!["d1".to_string(), "d3".to_string()] } else { vec!["d2".to_string()] };
        let jpeg = |p: &Path| (p == Path::new("/p/a.CR3")).then(|| PathBuf::from("/p/a.JPG"));
        let plan = DeletePlan::new(&[a.clone(), a2.clone(), a3.clone(), b2.clone(), a.clone()], ids, jpeg);
        assert_eq!(plan.items, [a.clone(), b2.clone()], "a duplicate of a photograph that goes goes with it");
        assert_eq!(plan.files, [PathBuf::from("/p/a.CR3")], "with all its duplicates, the file goes");
        assert_eq!(plan.duplicates, [b2.clone()]);
        assert_eq!(plan.following, 2);
        assert!(plan.renamed.is_empty());
        assert_eq!(plan.action_name("Recycle Bin"), "移到回收站");
        let name = |i: &Item| match &i.variant {
            None => i.file_name(),
            Some(id) => format!("{} ({id})", i.file_name()),
        };
        let q = plan.question(name, false, "Recycle Bin");
        assert_eq!(q.message, "要把 1 张照片移到回收站，并移除 1 个副本吗？");
        assert_eq!(
            q.information,
            "照片的文件、相机 JPEG 及其 Negs 评分和编辑会被移到回收站，连同它的 2 个副本。副本的评分和编辑会从其 .negs 文件中移除，照片本身保留。可以用“撤销”或从回收站中恢复。"
        );
        assert_eq!(q.button, "删除");

        // A photograph whose duplicates stay leaves its sidecar; the first left takes its place.
        let kept = DeletePlan::new(&[a.clone()], ids, jpeg);
        assert!(kept.files.is_empty() && kept.companions.is_empty());
        assert_eq!(kept.duplicates, [a.clone()]);
        assert_eq!(kept.renamed, [(a2.clone(), a.clone())]);
        assert_eq!(kept.after(&a2), a);
        assert_eq!(kept.after(&a3), a3);
        assert_eq!(kept.action_name("Trash"), "移除照片");
        let q = kept.question(name, false, "Trash");
        assert_eq!(q.message, "要移除“a.CR3”吗？");
        assert_eq!(
            q.information,
            "它的评分和编辑会从其 .negs 文件中移除；文件保留，并由它的副本“a.CR3 (d1)”顶替。可以用“撤销”把它恢复。"
        );
        assert_eq!(q.button, "移除");
        assert!(!DeletePlan::new(&[a.clone()], ids, jpeg).question(name, true, "Trash").message.contains("要永久删除"));
        let some = DeletePlan::new(&[a.clone(), a2.clone()], ids, jpeg);
        assert_eq!(some.renamed, [(a3.clone(), a.clone())]);
        assert_eq!(some.question(name, false, "Trash").message, "要移除 1 张照片和 1 个副本吗？");
        assert_eq!(some.action_name("Trash"), "移除照片");
        let one = DeletePlan::new(&[Item::photo("/p/c.jpg")], |_| vec![], |_| None);
        let q = one.question(name, false, "Trash");
        assert_eq!(q.message, "要把“c.jpg”移到废纸篓吗？");
        assert_eq!(q.information, "照片的文件及其 Negs 评分和编辑会被移到废纸篓。可以用“撤销”或从废纸篓中恢复。");
        assert_eq!(q.button, "移到废纸篓");
        let q = one.question(name, true, "Trash");
        assert_eq!(q.message, "要永久删除“c.jpg”吗？");
        assert_eq!(q.information, "此卷没有废纸篓，因此照片的文件及其 Negs 评分和编辑会被立即删除。此操作无法撤销。");
        let copies = DeletePlan::new(&[b2.clone()], ids, jpeg);
        assert_eq!(copies.action_name("Trash"), "移除副本");
        let q = copies.question(name, false, "Trash");
        assert_eq!(q.message, "要移除副本“b.CR3 (d2)”吗？");
        assert_eq!(q.button, "移除");
        assert_eq!(plan.without_files().items, [b2]);
    }

}
