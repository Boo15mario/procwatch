use std::collections::HashMap;

/// Build a map from parent PID to list of child PIDs.
pub fn build_tree(processes: &[(i32, i32)]) -> HashMap<i32, Vec<i32>> {
    let mut tree: HashMap<i32, Vec<i32>> = HashMap::new();
    for &(pid, ppid) in processes {
        tree.entry(ppid).or_default().push(pid);
    }
    // Sort children by PID for consistent ordering
    for children in tree.values_mut() {
        children.sort();
    }
    tree
}
