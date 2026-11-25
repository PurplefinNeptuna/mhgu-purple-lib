//! Pages inside pages (API version 5): which registered sets open from a page row of another, checked
//! once when registration closes. A set names its parent by the address of the parent's record (its
//! registry key) and the parent's row. A refusal never climbs up: a refused child leaves its parent
//! page in place, with that page row drawn blank.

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
    /// It would be more than `MAX_DEPTH` pages deep.
    TooDeep,
    /// Its parents lead back to itself.
    Cycle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In the Mod Options list.
    Top,
    /// Opened from row `row` of the set with registry index `parent`, `depth` pages deep (2..=8).
    Child { parent: usize, row: u32, depth: u8 },
    Refused(Refusal),
}

/// Place every set of `links` (registry order). `page_row(set, row)` says whether row `row` of the
/// set with registry index `set` is a page row by its checked shape.
pub fn place<const N: usize>(links: &[Link], page_row: impl Fn(usize, u32) -> bool) -> [Option<Place>; N] {
    let mut places = [None; N];
    let count = links.len().min(N);
    for (i, link) in links[..count].iter().enumerate() {
        places[i] = Some(match (link.passed, link.parent) {
            (false, _) => Place::Refused(Refusal::Own),
            (true, 0) => Place::Top,
            (true, parent) if !links[..count].iter().any(|l| l.key == parent) => Place::Refused(Refusal::NoParent),
            _ => continue,
        });
    }
    // Each round places the children whose parent is placed: one depth a round, in registry order,
    // so for two children of one row the earlier-registered is placed first.
    loop {
        let mut progress = false;
        for i in 0..count {
            if places[i].is_some() {
                continue;
            }
            let link = links[i];
            let Some(parent) = links[..count].iter().position(|l| l.key == link.parent) else { continue };
            let place = match places[parent] {
                None => continue,
                Some(Place::Refused(_)) => Place::Refused(Refusal::ParentRefused),
                Some(Place::Top) => child(&places, parent, link.parent_row, 1, &page_row),
                Some(Place::Child { depth, .. }) => child(&places, parent, link.parent_row, depth, &page_row),
            };
            places[i] = Some(place);
            progress = true;
        }
        if !progress {
            break;
        }
    }
    // What is still unplaced hangs off a loop of parents that never reaches a top page.
    for place in places[..count].iter_mut().filter(|p| p.is_none()) {
        *place = Some(Place::Refused(Refusal::Cycle));
    }
    places
}

fn child<const N: usize>(
    places: &[Option<Place>; N],
    parent: usize,
    row: u32,
    parent_depth: u8,
    page_row: &impl Fn(usize, u32) -> bool,
) -> Place {
    let taken = places
        .iter()
        .any(|p| matches!(p, Some(Place::Child { parent: q, row: r, .. }) if *q == parent && *r == row));
    if !page_row(parent, row) {
        Place::Refused(Refusal::NotAPageRow)
    } else if taken {
        Place::Refused(Refusal::SecondChild)
    } else if parent_depth >= MAX_DEPTH {
        Place::Refused(Refusal::TooDeep)
    } else {
        Place::Child { parent, row, depth: parent_depth + 1 }
    }
}
