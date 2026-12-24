//! The notes around one note, from the links written in the folder.

use std::collections::{HashMap, HashSet};

use crate::contract::{Graph, GraphEdge, GraphNode, LinkStatus};
use crate::links::{Names, bare};

/// Every note within `depth` links of the one at `path`, in either direction,
/// ordered by step and then name. `written` is each link as (note, target).
pub(crate) fn around(names: &Names, written: &[(String, String)], path: &str, depth: u8) -> Graph {
    // Every place a link names, by lowercased path: its path, and if it is missing.
    let mut places = HashMap::new();
    let mut links = HashSet::new();
    for (from, target) in written {
        let to = names.resolve(from, target);
        let (near, far) = (from.to_lowercase(), to.path.to_lowercase());
        if to.status == LinkStatus::Attachment || near == far {
            continue;
        }
        places.insert(near.clone(), (from.clone(), false));
        places
            .entry(far.clone())
            .or_insert((to.path, to.status == LinkStatus::Missing));
        links.insert((near, far));
    }

    let centre = path.to_lowercase();
    places
        .entry(centre.clone())
        .or_insert_with(|| (path.to_owned(), !names.has(path)));
    let mut steps = HashMap::from([(centre, 0)]);
    for step in 1..=depth {
        let reached: Vec<&String> = links
            .iter()
            .flat_map(|(from, to)| [(from, to), (to, from)])
            .filter(|(near, far)| {
                steps.get(*near) == Some(&(step - 1)) && !steps.contains_key(*far)
            })
            .map(|(_, far)| far)
            .collect();
        steps.extend(reached.into_iter().map(|far| (far.clone(), step)));
    }

    let mut nodes: Vec<GraphNode> = steps
        .iter()
        .map(|(key, &step)| {
            let (path, missing) = places[key].clone();
            let name = bare(path.rsplit('/').next().unwrap_or_default()).to_owned();
            GraphNode {
                path,
                name,
                step,
                missing,
            }
        })
        .collect();
    nodes.sort_by_cached_key(|node| {
        (
            node.step,
            node.name.to_lowercase(),
            node.path.to_lowercase(),
        )
    });

    let mut edges: Vec<_> = links
        .iter()
        .filter(|(from, to)| steps.contains_key(from) && steps.contains_key(to))
        .collect();
    edges.sort();
    let edges = edges
        .into_iter()
        .map(|(from, to)| GraphEdge {
            from: places[from].0.clone(),
            to: places[to].0.clone(),
        })
        .collect();
    Graph { nodes, edges }
}
