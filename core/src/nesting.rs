//! Pages inside pages (API version 5): which registered sets open from a page row of another, checked
//! once when registration closes. A set names its parent by the address of the parent's record (its
//! registry key) and the parent's row, or `ANY_ROW` to share one page between the parent's page rows
//! (version 6). A refusal never climbs up: a refused child leaves its parent page in place, with that
//! page row drawn blank.
use crate::api::ANY_ROW;
use crate::registry::{reserve, MAX_SLOTS};
use alloc::vec::Vec;

/// Pages deep at most, the top page counting as 1.
pub const MAX_DEPTH: u8 = 16;

/// One registered set as the check sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    /// The record address the mod registered the set with.
    pub key: u32,
    /// The parent's record address, 0 for a top page.
    pub parent: u32,
    pub parent_row: u32,
    /// The set passed its own checks (title and rows).
    pub passed: bool,
}

/// Why a set is not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It failed its own checks.
    Own,
    /// No registered set has the parent's record address.
    NoParent,
    /// The parent was refused.
    ParentRefused,
    /// The parent's row is not a page row.
    NotAPageRow,
    /// An earlier-registered set already opens from that row.
    SecondChild,
    /// An earlier-registered set is already the parent's shared page.
    SecondShared,
    /// It would be more than `MAX_DEPTH` pages deep.
    TooDeep,
    /// Its parents lead back to itself.
    Cycle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In the Mod Options list.
    Top,
    /// Opened from row `row` of the set with registry index `parent`, `ANY_ROW` for a shared page,
    /// `depth` pages deep (2..=16).
    Child { parent: usize, row: u32, depth: u8 },
    Refused(Refusal),
}

/// A page another page opens, by registry indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Child {
    row: u32,
    parent: u16,
    child: u16,
}

pub struct Placement {
    /// Per registered set, in registry order.
    pub places: Vec<Place>,
    /// Every child page in place, sorted by parent and row.
    pub children: Vec<Child>,
}

fn list<T>(count: usize) -> Option<Vec<T>> {
    let mut list = Vec::new();
    reserve(&mut list, count).then_some(list)
}

/// Place every set of `links` (registry order). `page_row(set, row)` says whether row `row` of the
/// set with registry index `set` may open a page. None when the heap has no room for the lists.
pub fn place(links: &[Link], page_row: impl Fn(usize, u32) -> bool) -> Option<Placement> {
    let count = links.len().min(MAX_SLOTS);
    let mut keys = list::<(u32, u16)>(count)?;
    keys.extend(links[..count].iter().enumerate().map(|(i, link)| (link.key, i as u16)));
    keys.sort_unstable();
    let mut places = list::<Place>(count)?;
    let mut children = list::<Child>(count)?;
    // The sets placed so far, whose children come next. A set still at `Cycle` at the end hangs off a
    // loop of parents that never reaches a top page.
    let mut queue = list::<u16>(count)?;
    for (i, link) in links[..count].iter().enumerate() {
        let at = keys.partition_point(|&(key, _)| key < link.parent);
        let parent = keys.get(at).filter(|&&(key, _)| key == link.parent);
        let place = match (link.passed, link.parent, parent) {
            (false, ..) => Place::Refused(Refusal::Own),
            (true, 0, _) => Place::Top,
            (true, _, None) => Place::Refused(Refusal::NoParent),
            (true, _, Some(&(_, parent))) => {
                children.push(Child {
                    row: link.parent_row,
                    parent,
                    child: i as u16,
                });
                Place::Refused(Refusal::Cycle)
            }
        };
        if place != Place::Refused(Refusal::Cycle) {
            queue.push(i as u16);
        }
        places.push(place);
    }
    // For two children of one row, the earlier-registered comes first.
    children.sort_unstable_by_key(|c| (c.parent, c.row, c.child));
    let mut next = 0;
    while let Some(&parent) = queue.get(next) {
        next += 1;
        let first = children.partition_point(|c| c.parent < parent);
        for at in first..children.len() {
            let child = children[at];
            if child.parent != parent {
                break;
            }
            let taken = at > first && children[at - 1].row == child.row;
            places[child.child as usize] = match places[parent as usize] {
                Place::Refused(_) => Place::Refused(Refusal::ParentRefused),
                Place::Top => below(child, 1, taken, &page_row),
                Place::Child { depth, .. } => below(child, depth, taken, &page_row),
            };
            queue.push(child.child);
        }
    }
    children.retain(|c| matches!(places[c.child as usize], Place::Child { .. }));
    Some(Placement { places, children })
}

fn below(child: Child, parent_depth: u8, taken: bool, page_row: &impl Fn(usize, u32) -> bool) -> Place {
    let shared = child.row == ANY_ROW;
    let parent = child.parent as usize;
    if !shared && !page_row(parent, child.row) {
        Place::Refused(Refusal::NotAPageRow)
    } else if taken && shared {
        Place::Refused(Refusal::SecondShared)
    } else if taken {
        Place::Refused(Refusal::SecondChild)
    } else if parent_depth >= MAX_DEPTH {
        Place::Refused(Refusal::TooDeep)
    } else {
        Place::Child {
            parent,
            row: child.row,
            depth: parent_depth + 1,
        }
    }
}

/// The page that row `row` of set `parent` opens: the one that names the row, else the shared one.
pub fn child_of(children: &[Child], parent: usize, row: u32) -> Option<usize> {
    [row, ANY_ROW].iter().find_map(|&row| {
        let at = children
            .binary_search_by_key(&(parent, row), |c| (c.parent as usize, c.row))
            .ok()?;
        Some(children[at].child as usize)
    })
}
