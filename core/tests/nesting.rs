//! Pages inside pages: placing registered sets as top pages or children, and every refusal.
use purple_lib_core::api::ANY_ROW;
use purple_lib_core::nesting::{child_of, place, Link, Place, Refusal, MAX_DEPTH};

fn top(key: u32) -> Link {
    Link { key, parent: 0, parent_row: 0, passed: true }
}
fn under(key: u32, parent: u32, parent_row: u32) -> Link {
    Link { key, parent, parent_row, passed: true }
}
/// Row 0 of every set is a page row; the others are not.
fn row_zero(_: usize, row: u32) -> bool {
    row == 0
}
fn placed(links: &[Link]) -> Vec<Place> {
    place(links, row_zero).unwrap().places
}

#[test]
fn children_are_placed_whatever_the_registration_order() {
    // The grandchild and the child are registered before their parents.
    let places = placed(&[under(30, 20, 0), under(20, 10, 0), top(10)]);
    assert_eq!(places[2], Place::Top);
    assert_eq!(places[1], Place::Child { parent: 2, row: 0, depth: 2 });
    assert_eq!(places[0], Place::Child { parent: 1, row: 0, depth: 3 });
}

#[test]
fn a_child_needs_a_registered_passing_parent_and_a_page_row() {
    let mut refused = top(10);
    refused.passed = false;
    let places = placed(&[refused, under(20, 10, 0), under(30, 99, 0), top(40), under(50, 40, 1)]);
    assert_eq!(places[0], Place::Refused(Refusal::Own));
    assert_eq!(places[1], Place::Refused(Refusal::ParentRefused));
    assert_eq!(places[2], Place::Refused(Refusal::NoParent));
    assert_eq!(places[4], Place::Refused(Refusal::NotAPageRow), "row 1 is not a page row");
}

#[test]
fn the_first_registered_child_of_a_row_wins() {
    let places = placed(&[top(10), under(20, 10, 0), under(30, 10, 0)]);
    assert_eq!(places[1], Place::Child { parent: 0, row: 0, depth: 2 });
    assert_eq!(places[2], Place::Refused(Refusal::SecondChild));
}

#[test]
fn a_refused_child_leaves_its_parent_and_takes_its_own_children() {
    let places = placed(&[top(10), under(20, 10, 1), under(30, 20, 0)]);
    assert_eq!(places[0], Place::Top, "the parent stays");
    assert_eq!(places[1], Place::Refused(Refusal::NotAPageRow));
    assert_eq!(places[2], Place::Refused(Refusal::ParentRefused));
}

#[test]
fn pages_go_sixteen_deep_and_no_deeper() {
    assert_eq!(MAX_DEPTH, 16);
    // Keys 1..=17: page n opens from row 0 of page n - 1.
    let deepest = MAX_DEPTH as usize;
    let chain: Vec<Link> = (1..=deepest as u32 + 1).map(|k| if k == 1 { top(k) } else { under(k, k - 1, 0) }).collect();
    let places = placed(&chain);
    assert_eq!(places[deepest - 1], Place::Child { parent: deepest - 2, row: 0, depth: MAX_DEPTH });
    assert_eq!(places[deepest], Place::Refused(Refusal::TooDeep));
}

#[test]
fn parents_that_loop_are_refused() {
    let places = placed(&[under(10, 20, 0), under(20, 10, 0), under(30, 30, 0), top(40), under(50, 10, 0)]);
    assert_eq!(&places[..3], [Place::Refused(Refusal::Cycle); 3]);
    assert_eq!(places[3], Place::Top);
    assert_eq!(places[4], Place::Refused(Refusal::Cycle), "hangs off the loop");
}

#[test]
fn a_shared_page_opens_from_every_row_no_other_page_names() {
    let links = [top(10), under(20, 10, ANY_ROW), under(30, 10, 0), under(40, 10, ANY_ROW), under(50, 20, ANY_ROW)];
    let placement = place(&links, row_zero).unwrap();
    let shared = |parent, depth| Place::Child { parent, row: ANY_ROW, depth };
    assert_eq!(placement.places[1], shared(0, 2));
    assert_eq!(placement.places[2], Place::Child { parent: 0, row: 0, depth: 2 });
    assert_eq!(placement.places[3], Place::Refused(Refusal::SecondShared));
    assert_eq!(placement.places[4], shared(1, 3), "a shared page has its own shared page");
    let opens = |parent, row| child_of(&placement.children, parent, row);
    assert_eq!((opens(0, 0), opens(0, 2), opens(0, 300)), (Some(2), Some(1), Some(1)));
    assert_eq!((opens(1, 65534), opens(2, 0)), (Some(4), None));
}

#[test]
fn a_row_and_a_parent_past_255_keep_their_numbers() {
    let mut links: Vec<Link> = (1..=301).map(top).collect();
    links.push(under(1000, 301, 300));
    links.push(under(1001, 301, 44));
    let placement = place(&links, |_, _| true).unwrap();
    assert_eq!(placement.places[301], Place::Child { parent: 300, row: 300, depth: 2 });
    assert_eq!(child_of(&placement.children, 300, 300), Some(301));
    assert_eq!(child_of(&placement.children, 300, 44), Some(302));
    assert_eq!((child_of(&placement.children, 44, 300), child_of(&placement.children, 300, 45)), (None, None));
}

/// Every set the registry holds, placed in linear rounds: wide, and as one long refused chain.
#[test]
fn every_set_is_placed_in_reasonable_time() {
    let count = purple_lib_core::registry::MAX_SLOTS as u32;
    let start = std::time::Instant::now();
    let wide: Vec<Link> = (1..=count).map(|k| if k == 1 { top(1) } else { under(k, 1, k - 2) }).collect();
    let placement = place(&wide, |_, _| true).unwrap();
    assert_eq!(placement.children.len(), count as usize - 1);
    assert_eq!(child_of(&placement.children, 0, 65000), Some(65001));
    // The deepest page is registered first.
    let chain: Vec<Link> = (1..=count).rev().map(|k| if k == 1 { top(1) } else { under(k, k - 1, 0) }).collect();
    let placement = place(&chain, |_, _| true).unwrap();
    assert_eq!(placement.children.len(), MAX_DEPTH as usize - 1);
    assert_eq!(placement.places[0], Place::Refused(Refusal::ParentRefused));
    println!("{count} sets placed twice in {:?}", start.elapsed());
    assert!(start.elapsed().as_secs() < 10);
}
