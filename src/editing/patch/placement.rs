//! Search in the original lines. A location is a zero-based
//! line, even for a pure insertion (the gap before that line). No path,
//! syntax, or presentation decisions belong here.

use std::ops::Range;

pub(super) struct Search<'a> {
    pub number: usize,
    pub old: Vec<&'a str>,
    pub new: Vec<&'a str>,
    pub allowed: Range<usize>,
    /// Part of the match that must follow the preceding change. Neighbours
    /// may read the same unchanged context.
    pub changed: Range<usize>,
    pub end: bool,
    /// A plan fixes the location. Check that slice alone on replay.
    pub recorded: Option<usize>,
}

pub(super) enum Failure {
    Missing {
        already: Option<usize>,
        closest: Vec<(usize, bool)>,
    },
    Ambiguous(Vec<usize>),
    Overlap(usize),
}

impl Search<'_> {
    pub(super) fn unique(&self, lines: &[&str]) -> Option<usize> {
        match self.matches(lines, &self.old).as_slice() {
            [at] => Some(*at),
            _ => None,
        }
    }

    fn matches(&self, lines: &[&str], pattern: &[&str]) -> Vec<usize> {
        let mut exact = Vec::new();
        let mut trailing = Vec::new();
        let mut check = |at: usize| {
            let Some(end) = at.checked_add(pattern.len()) else {
                return;
            };
            if at < self.allowed.start || end > self.allowed.end || self.end && end != lines.len() {
                return;
            }
            let Some(slice) = lines.get(at..end) else {
                return;
            };
            if slice == pattern {
                exact.push(at);
            } else if exact.is_empty()
                && slice
                    .iter()
                    .zip(pattern)
                    .all(|(a, b)| a.trim_end() == b.trim_end())
            {
                trailing.push(at);
            }
        };
        if let Some(at) = self.recorded {
            check(at);
        } else if pattern.is_empty() {
            check(lines.len());
        } else if let Some(last) = self.allowed.end.checked_sub(pattern.len()) {
            for at in self.allowed.start..=last {
                check(at);
            }
        }
        if exact.is_empty() { trailing } else { exact }
    }
}

/// Only use order to break ties if an ordered solution exists. A miss
/// supplies no bound. In particular, unique matches never need reordering
/// by the author of the patch.
fn narrow(searches: &[Search<'_>], choices: &mut [Vec<usize>]) {
    let mut lower = 0;
    let mut bounds = Vec::new();
    for (search, places) in searches.iter().zip(choices.iter()) {
        bounds.push(lower);
        if places.is_empty() {
            continue;
        }
        let Some(first) = places
            .iter()
            .find(|&&at| at + search.changed.start >= lower)
        else {
            return;
        };
        lower = first + search.changed.end;
    }
    let mut upper = usize::MAX;
    for ((search, places), lower) in searches.iter().zip(choices).zip(bounds).rev() {
        places.retain(|&at| at + search.changed.start >= lower && at + search.changed.end <= upper);
        if let Some(last) = places.last() {
            upper = last + search.changed.start;
        }
    }
}

pub(super) fn place(lines: &[&str], searches: &[Search<'_>]) -> Vec<Result<usize, Failure>> {
    let mut choices: Vec<_> = searches.iter().map(|s| s.matches(lines, &s.old)).collect();
    narrow(searches, &mut choices);
    let mut placed = Vec::new();
    let mut results = Vec::new();
    for (index, (search, places)) in searches.iter().zip(choices).enumerate() {
        results.push(match places.as_slice() {
            [] => {
                let already = match search.matches(lines, &search.new).as_slice() {
                    [at] if !search.new.is_empty() => Some(at + search.changed.start),
                    _ => None,
                };
                Err(Failure::Missing {
                    already,
                    closest: closest(lines, search),
                })
            }
            [at] => {
                placed.push((at + search.changed.start, at + search.changed.end, index));
                Ok(*at)
            }
            _ => Err(Failure::Ambiguous(places)),
        });
    }
    placed.sort_unstable();
    let mut previous = None;
    for (start, end, index) in placed {
        if let Some((until, number)) = previous
            && start < until
        {
            results[index] = Err(Failure::Overlap(number));
            if end <= until {
                continue;
            }
        }
        previous = Some((end, searches[index].number));
    }
    results
}

/// Longest in-order match, preferring the tightest span on ties. Keep
/// only one row of prefix scores, with the first pair of each best
/// subsequence. Reconstruct matching lines in the winning interval.
fn closest(lines: &[&str], search: &Search<'_>) -> Vec<(usize, bool)> {
    let range = search.allowed.clone();
    let old = &search.old;
    let mut scores = vec![(0usize, 0usize, 0usize); old.len() + 1];
    let mut best = (0, std::cmp::Reverse(usize::MAX));
    let mut interval = range.start..range.start;
    let mut first = 0;
    for i in range.clone() {
        let mut previous = scores[0];
        for (j, wanted) in old.iter().enumerate() {
            let mut score = scores[j].max(scores[j + 1]);
            if lines[i].trim() == wanted.trim() {
                let (n, start, head) = previous;
                let (start, head) = if n == 0 { (i, j) } else { (start, head) };
                score = score.max((n + 1, start, head));
                let rank = (n + 1, std::cmp::Reverse(i - start));
                if rank > best {
                    best = rank;
                    interval = start..i + 1;
                    first = head;
                }
            }
            previous = std::mem::replace(&mut scores[j + 1], score);
        }
    }
    // Align a second time in that interval, backwards. Store the trace
    // only for matching pairs, without a file-sized matrix.
    let mut trace = Vec::new();
    let mut heads = vec![None; old.len() + 1];
    let mut lengths = vec![0; old.len() + 1];
    for i in interval.clone() {
        for j in (0..old.len()).rev() {
            if old[j].trim() == lines[i].trim() && lengths[j] + 1 > lengths[j + 1] {
                trace.push((i, j, heads[j]));
                heads[j + 1] = Some(trace.len() - 1);
                lengths[j + 1] = lengths[j] + 1;
            }
        }
        for j in 0..old.len() {
            if lengths[j] > lengths[j + 1] {
                heads[j + 1] = heads[j];
                lengths[j + 1] = lengths[j];
            }
        }
    }
    let mut same = vec![false; interval.len()];
    let mut tail = 0;
    let mut at = heads[old.len()];
    while let Some(index) = at {
        let (i, j, parent) = trace[index];
        same[i - interval.start] = old[j].trim_end() == lines[i].trim_end();
        tail = tail.max(j);
        at = parent;
    }
    if interval.is_empty() {
        // No equal line. A common prefix is a useful tie-breaker for a
        // one-line edit, especially when the value at its end changed.
        let wanted = old.first().copied().unwrap_or_default();
        let at = range
            .clone()
            .rev()
            .max_by_key(|&i| {
                lines[i]
                    .trim_start()
                    .chars()
                    .zip(wanted.trim_start().chars())
                    .take_while(|(a, b)| a == b)
                    .count()
            })
            .unwrap_or(range.start);
        interval = at..(at + old.len()).min(range.end);
        same.resize(interval.len(), false);
        tail = old.len().saturating_sub(1);
    }
    let context = if old.len() < 4 { 2 } else { 0 };
    let before = interval
        .start
        .saturating_sub(first + context)
        .max(range.start);
    let after = (interval.end + old.len().saturating_sub(tail + 1) + context).min(range.end);
    (before..after)
        .map(|i| {
            let differs = if interval.contains(&i) {
                !same[i - interval.start]
            } else {
                i >= interval.start.saturating_sub(first)
                    && i < interval.end + old.len().saturating_sub(tail + 1)
            };
            (i, differs)
        })
        .collect()
}
