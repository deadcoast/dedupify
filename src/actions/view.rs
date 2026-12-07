//! One group on screen, whichever kind (Phase 12, SC-05): what the
//! workspace, a keeper change and the preview need from a group without
//! asking whether it is exact, near or video. `Found::views` walks them in
//! the order they are numbered on screen — exact, then near, then video —
//! so no caller counts offsets across the three lists.

use std::path::{Path, PathBuf};

use crate::exact::Group;
use crate::kind::{has_ext, IMAGE_EXT, VIDEO_EXT};
use crate::near::NearGroup;
use crate::preview::Visual;
use crate::util::fmt_bytes;
use crate::video::VideoGroup;
use crate::workspace::state::{Lock, Role};

use super::Found;

/// One piece of a member's evidence against its keeper: a distance that
/// must stay at or under its limit, or a score that must reach it.
#[derive(Debug, Clone, PartialEq)]
pub struct Meter {
    pub name: &'static str,
    pub value: f64,
    pub limit: f64,
    /// A distance (lower is closer) rather than a score.
    pub distance: bool,
    /// Whether the program weighed it (PDQ on a flat picture does not).
    pub counts: bool,
}

impl Meter {
    fn distance(name: &'static str, value: u32, limit: u32) -> Meter {
        Meter {
            name,
            value: value as f64,
            limit: limit as f64,
            distance: true,
            counts: true,
        }
    }

    fn score(name: &'static str, value: f32, limit: f32) -> Meter {
        Meter {
            name,
            value: value as f64,
            limit: limit as f64,
            distance: false,
            counts: true,
        }
    }

    /// Within its limit.
    pub fn within(&self) -> bool {
        if self.distance {
            self.value <= self.limit
        } else {
            self.value >= self.limit
        }
    }
}

pub(crate) trait GroupView {
    /// Files in the group, the keeper first.
    fn len(&self) -> usize;
    /// File `i` (0 is the keeper).
    fn path(&self, i: usize) -> &Path;
    /// Its size in bytes.
    fn size(&self, i: usize) -> u64;
    /// What a person may do with file `i`: the program's own rule decides
    /// `Act` and `Hand`; another shot and a RAW are locked.
    fn role(&self, i: usize) -> Role;
    /// File `i` in words, against the keeper.
    fn words(&self, i: usize) -> String;
    /// File `i` as something to look at.
    fn visual(&self, i: usize) -> Option<Visual>;
    /// Its pixels, when its kind reads them.
    fn dims(&self, _i: usize) -> Option<(u32, u32)> {
        None
    }
    /// When it was last written.
    fn mtime(&self, i: usize) -> std::time::SystemTime;
    /// Its evidence against the keeper (none for the keeper, none for a
    /// byte-for-byte copy: its evidence is every byte).
    fn meters(&self, _i: usize) -> Vec<Meter> {
        Vec::new()
    }
    /// Make file `i` the keeper (`0 < i < len`); the others are related to
    /// it afresh.
    fn set_keeper(&mut self, i: usize);
    /// What acting on the group would free, as its header says.
    fn reclaim(&self) -> u64;
}

impl GroupView for Group {
    fn reclaim(&self) -> u64 {
        self.reclaimable()
    }

    fn mtime(&self, i: usize) -> std::time::SystemTime {
        self.members[i].mtime
    }

    fn len(&self) -> usize {
        self.members.len()
    }
    fn path(&self, i: usize) -> &Path {
        &self.members[i].path
    }
    fn size(&self, i: usize) -> u64 {
        self.members[i].size
    }
    fn role(&self, i: usize) -> Role {
        if i == 0 {
            Role::Keeper
        } else {
            Role::Act
        }
    }
    fn words(&self, _: usize) -> String {
        format!("same bytes, {}", fmt_bytes(self.size))
    }
    fn visual(&self, i: usize) -> Option<Visual> {
        let p: PathBuf = self.members.get(i)?.path.clone();
        if has_ext(&p, VIDEO_EXT) {
            Some(Visual::Video(p, 0.0))
        } else if has_ext(&p, IMAGE_EXT) {
            Some(Visual::Image(p))
        } else {
            None
        }
    }
    fn set_keeper(&mut self, i: usize) {
        let m = self.members.remove(i);
        self.members.insert(0, m);
    }
}

impl GroupView for NearGroup {
    fn reclaim(&self) -> u64 {
        self.reclaimable()
    }

    fn dims(&self, i: usize) -> Option<(u32, u32)> {
        let s = &self.members.get(i)?.hashed.sig;
        Some((s.width, s.height))
    }

    fn mtime(&self, i: usize) -> std::time::SystemTime {
        self.members[i].hashed.rep.cand.mtime
    }

    /// dHash, pHash and PDQ distances, then the fit and the descriptor
    /// when they were measured.
    fn meters(&self, i: usize) -> Vec<Meter> {
        use crate::perceptual::{DHASH_MAX, PHASH_MAX};
        let Some(r) = self.members.get(i).and_then(|m| m.relation) else {
            return Vec::new();
        };
        let mut v = vec![
            Meter::distance("dHash", r.d, DHASH_MAX),
            Meter::distance("pHash", r.p, PHASH_MAX),
            Meter {
                counts: r.q_quality >= crate::pdq::PDQ_QUALITY_MIN,
                ..Meter::distance("PDQ", r.q, crate::pdq::PDQ_MAX)
            },
        ];
        if let Some(f) = r.fit {
            v.push(Meter::score("fit", f.ncc, crate::geometry::FIT_MIN));
        }
        if let Some(d) = r.deep {
            v.push(Meter::score("SSCD", d, crate::deep::DEEP_MIN));
        }
        v
    }

    fn len(&self) -> usize {
        self.members.len()
    }
    fn path(&self, i: usize) -> &Path {
        &self.members[i].hashed.rep.cand.path
    }
    fn size(&self, i: usize) -> u64 {
        self.members[i].hashed.rep.cand.size
    }
    fn role(&self, i: usize) -> Role {
        match (i, self.members[i].relation) {
            (0, _) | (_, None) => Role::Keeper,
            (_, Some(r)) if r.kin => Role::Locked(Lock::Kin),
            (_, Some(r)) if r.raw => Role::Locked(Lock::Raw),
            (_, Some(r)) if r.listed_only() => Role::Hand,
            (_, Some(r)) if r.confirmed() => Role::Act,
            _ => Role::Hand,
        }
    }
    fn words(&self, i: usize) -> String {
        let k = &self.members[0].hashed;
        let m = &self.members[i];
        m.relation
            .map(|r| r.words(k, &m.hashed))
            .unwrap_or_default()
    }
    fn visual(&self, i: usize) -> Option<Visual> {
        Some(Visual::Image(
            self.members.get(i)?.hashed.rep.cand.path.clone(),
        ))
    }
    fn set_keeper(&mut self, i: usize) {
        NearGroup::set_keeper(self, i)
    }
}

impl GroupView for VideoGroup {
    fn reclaim(&self) -> u64 {
        self.reclaimable()
    }

    fn dims(&self, i: usize) -> Option<(u32, u32)> {
        let m = &self.members.get(i)?.hashed.sig.meta;
        Some((m.width, m.height))
    }

    fn mtime(&self, i: usize) -> std::time::SystemTime {
        self.members[i].hashed.rep.cand.mtime
    }

    /// The frames' median distances where the timelines line up, then
    /// TMK's two levels.
    fn meters(&self, i: usize) -> Vec<Meter> {
        use crate::perceptual::{DHASH_MAX, PHASH_MAX};
        let Some(r) = self.members.get(i).and_then(|m| m.relation) else {
            return Vec::new();
        };
        let mut v = Vec::new();
        if let Some((d, p, q)) = r.pos {
            v.push(Meter::distance("dHash", d, DHASH_MAX));
            v.push(Meter::distance("pHash", p, PHASH_MAX));
            v.push(Meter::distance("PDQ", q, crate::pdq::PDQ_MAX));
        }
        v.push(Meter::score("TMK 1", r.level1, crate::video::LEVEL1_MIN));
        v.push(Meter::score("TMK 2", r.level2, crate::video::LEVEL2_MIN));
        v
    }

    fn len(&self) -> usize {
        self.members.len()
    }
    fn path(&self, i: usize) -> &Path {
        &self.members[i].hashed.rep.cand.path
    }
    fn size(&self, i: usize) -> u64 {
        self.members[i].hashed.rep.cand.size
    }
    fn role(&self, i: usize) -> Role {
        match (i, self.members[i].relation) {
            (0, _) | (_, None) => Role::Keeper,
            (_, Some(r)) if r.confirmed() => Role::Act,
            _ => Role::Hand,
        }
    }
    fn words(&self, i: usize) -> String {
        let k = &self.members[0].hashed;
        let m = &self.members[i];
        m.relation
            .map(|r| r.words(&k.sig, &m.hashed.sig))
            .unwrap_or_default()
    }
    fn visual(&self, i: usize) -> Option<Visual> {
        let m = self.members.get(i)?;
        Some(Visual::Video(
            m.hashed.rep.cand.path.clone(),
            m.hashed.sig.meta.duration,
        ))
    }
    fn set_keeper(&mut self, i: usize) {
        VideoGroup::set_keeper(self, i)
    }
}

impl Found {
    /// Every group in on-screen order: exact, near, video.
    pub(crate) fn views(&self) -> impl Iterator<Item = &dyn GroupView> {
        self.groups
            .iter()
            .map(|g| g as &dyn GroupView)
            .chain(self.near.iter().map(|g| g as &dyn GroupView))
            .chain(self.video.iter().map(|g| g as &dyn GroupView))
    }

    /// On-screen group `i` (0-based), by index into its list: walking
    /// the chained lists to `i` made `batch`'s keeper moves quadratic
    /// (half a second for 4,926 groups, Phase 20).
    pub(crate) fn view(&self, i: usize) -> Option<&dyn GroupView> {
        let (e, n) = (self.groups.len(), self.near.len());
        if i < e {
            Some(&self.groups[i])
        } else if i < e + n {
            Some(&self.near[i - e])
        } else {
            self.video.get(i - e - n).map(|g| g as &dyn GroupView)
        }
    }

    /// On-screen group `i` (0-based), to change.
    pub(crate) fn view_mut(&mut self, i: usize) -> Option<&mut dyn GroupView> {
        let (e, n) = (self.groups.len(), self.near.len());
        if i < e {
            Some(&mut self.groups[i])
        } else if i < e + n {
            Some(&mut self.near[i - e])
        } else {
            self.video
                .get_mut(i - e - n)
                .map(|g| g as &mut dyn GroupView)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::Tier;
    use crate::walk::Candidate;

    fn exact(names: &[&str]) -> Group {
        Group {
            size: 10,
            hash: [0; 32],
            tier: Tier::Full,
            members: names
                .iter()
                .map(|n| Candidate {
                    path: PathBuf::from(n),
                    size: 10,
                    mtime: std::time::SystemTime::UNIX_EPOCH,
                })
                .collect(),
        }
    }

    #[test]
    fn views_follow_the_screen_and_keepers_move() {
        let mut f = Found {
            groups: vec![
                exact(&["a.jpg", "b.jpg"]),
                exact(&["c.mp4", "d.mp4", "e.mp4"]),
            ],
            near: Vec::new(),
            scan: Default::default(),
            pipe: Default::default(),
            images_seen: 0,
            video: Vec::new(),
            videos_seen: 0,
            video_tools_missing: false,
            stalled: Vec::new(),
            held: Default::default(),
        };
        assert_eq!(f.group_count(), 2);
        let order: Vec<&Path> = f.views().map(|g| g.path(0)).collect();
        assert_eq!(order, [Path::new("a.jpg"), Path::new("c.mp4")]);
        let g = f.view(1).unwrap();
        assert_eq!(
            (g.len(), g.role(0), g.role(2)),
            (3, Role::Keeper, Role::Act)
        );
        assert_eq!(g.words(1), "same bytes, 10 B");
        assert!(matches!(g.visual(1), Some(Visual::Video(..))));
        assert!(f.view(2).is_none());
        // through the screen's numbering, 1-based, as the workspace asks
        assert!(f.set_keeper(2, 2));
        assert_eq!(f.view(1).unwrap().path(0), Path::new("e.mp4"));
        assert!(!f.set_keeper(2, 0) && !f.set_keeper(2, 3) && !f.set_keeper(3, 1));
        assert!(!f.set_keeper(0, 1));
    }
}
