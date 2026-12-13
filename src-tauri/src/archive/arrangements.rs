//! Project saved grouping relationships without rewriting any owning archive.
//! Exact source membership and a persisted manual-merge directive are evidence;
//! timestamps, duration windows, directory depth and file counts are not.

use std::collections::{HashMap, HashSet};

use super::catalog::{CatalogTrip, SavedTripVersion};

fn version(trip: &CatalogTrip) -> SavedTripVersion {
    SavedTripVersion {
        reference: trip.reference.clone(),
        segment_count: trip.segment_count,
        timelapse_count: trip.timelapse_count,
        tag_count: trip.tag_count,
        requires_full_archive: trip.requires_full_archive,
        partial: trip.partial,
    }
}

fn complete(trip: &CatalogTrip) -> bool {
    !trip.partial && !trip.unresolved_paths && !trip.recordings.is_empty()
}

fn contains(container: &CatalogTrip, member: &CatalogTrip) -> bool {
    container.recordings.len() > member.recordings.len()
        && member
            .recordings
            .iter()
            .all(|path| container.recordings.binary_search(path).is_ok())
}

pub(super) fn project(mut entries: Vec<CatalogTrip>) -> Vec<CatalogTrip> {
    // The discovery order already prefers the specific owner for equal data.
    // A recorded user merge takes precedence over that presentation fallback.
    entries.sort_by_key(|trip| !trip.manual_merge);
    let mut trips: Vec<CatalogTrip> = Vec::new();
    let mut equivalents: HashMap<Vec<String>, usize> = HashMap::new();
    for mut entry in entries {
        let mut membership = entry.membership.clone();
        membership.sort();
        if !entry.unresolved_paths && !entry.recordings.is_empty() {
            if let Some(index) = equivalents.get(&membership) {
                trips[*index].other_versions.push(version(&entry));
                trips[*index]
                    .other_versions
                    .append(&mut entry.other_versions);
                continue;
            }
            equivalents.insert(membership, trips.len());
        }
        trips.push(entry);
    }

    let mut by_source: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, trip) in trips.iter().enumerate().filter(|(_, trip)| complete(trip)) {
        for path in &trip.recordings {
            by_source.entry(path).or_default().push(index);
        }
    }
    let mut pairs = HashSet::new();
    for indices in by_source.values() {
        for (position, first) in indices.iter().enumerate() {
            for second in &indices[position + 1..] {
                pairs.insert((*first, *second));
            }
        }
    }
    let mut conflicts = vec![false; trips.len()];
    for (first, second) in pairs {
        let a = &trips[first];
        let b = &trips[second];
        let separate_owners = a.reference.owner_root != b.reference.owner_root;
        if !(separate_owners
            && ((a.manual_merge && contains(a, b)) || (b.manual_merge && contains(b, a))))
        {
            conflicts[first] = true;
            conflicts[second] = true;
        }
    }

    let mut parents = vec![None; trips.len()];
    for (index, trip) in trips.iter().enumerate().filter(|(_, trip)| complete(trip)) {
        let candidates: Vec<_> = by_source[trip.recordings[0].as_str()]
            .iter()
            .copied()
            .filter(|candidate| {
                let container = &trips[*candidate];
                container.reference.owner_root != trip.reference.owner_root
                    && container.manual_merge
                    && contains(container, trip)
            })
            .collect();
        if let Some(smallest) = candidates
            .iter()
            .min_by_key(|candidate| trips[**candidate].recordings.len())
        {
            // Competing, crossing merges have no inferred winner. A unique
            // nearest superset is safe only when all other candidates contain it.
            if candidates
                .iter()
                .all(|other| other == smallest || contains(&trips[*other], &trips[*smallest]))
            {
                parents[index] = Some(*smallest);
            } else {
                conflicts[index] = true;
            }
        }
    }
    drop(by_source);
    for (trip, conflict) in trips.iter_mut().zip(conflicts) {
        trip.overlap_conflict = conflict;
    }

    // Strict containment makes this a finite forest. Move complete entries,
    // including references, cached-result counts and any nested alternatives.
    let mut children = vec![Vec::new(); trips.len()];
    for (child, parent) in parents.iter().enumerate() {
        if let Some(parent) = parent {
            children[*parent].push(child);
        }
    }
    fn take(
        index: usize,
        trips: &mut [Option<CatalogTrip>],
        children: &[Vec<usize>],
    ) -> CatalogTrip {
        let mut trip = trips[index]
            .take()
            .expect("strict containment has no cycles");
        for child in &children[index] {
            trip.contained_trips.push(take(*child, trips, children));
        }
        trip
    }
    let mut available: Vec<_> = trips.into_iter().map(Some).collect();
    parents
        .iter()
        .enumerate()
        .filter_map(|(index, parent)| {
            parent
                .is_none()
                .then(|| take(index, &mut available, &children))
        })
        .collect()
}
