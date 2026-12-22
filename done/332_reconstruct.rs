use std::collections::HashMap;

impl Solution {
    pub fn find_itinerary(tickets: Vec<Vec<String>>) -> Vec<String> {
        let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
        for ticket in &tickets {
            graph
                .entry(ticket[0].as_str())
                .or_default()
                .push(ticket[1].as_str());
        }

        for dests in graph.values_mut() {
            dests.sort_unstable_by(|a, b| b.cmp(a));
        }

        let mut route = Vec::with_capacity(tickets.len() + 1);
        let mut stack = vec!["JFK"];

        while let Some(&curr) = stack.last() {
            if let Some(next) = graph.get_mut(curr).and_then(|dests| dests.pop()) {
                stack.push(next);
            } else {
                route.push(stack.pop().unwrap().to_string());
            }
        }

        route.reverse();
        route
    }
}
