//! Joint-decision search with an exact reference and a bounded candidate mode.
//! A caller binds the callbacks to one immutable alliance observation.
//! Copy of the repository's rust/drive-coach with one addition: `keep` names targets that must survive the shortlist.

/// One feasible instruction. The caller retains its target and parameters under
/// the candidate index. Features include actor, task, and public context.
#[derive(Debug, Clone)]
pub struct Task {
    pub kind: usize,
    pub features: Vec<f64>,
}

#[derive(Debug, PartialEq)]
pub struct Assignment {
    /// Index into each actor's own candidate list.
    pub choices: Vec<usize>,
    pub value: f64,
}

/// Rows 0..kinds give individual utilities. Rows kinds..2*kinds give directed
/// interaction utilities, with a one-hot partner action preceding relation data.
/// The policy has width `width` in both cases. Use a singleton list for a busy
/// actor. Only rule or physical exclusions belong in `allowed`.
///
/// The tie draw must return an independent uniform in [0, 1). Keep it separate
/// from referee randomness. Returns None if no joint assignment is feasible.
pub fn assign(
    tasks: &[Vec<Task>],
    kinds: usize,
    width: usize,
    score: impl Fn(usize, &[f64]) -> f64,
    relation: impl Fn(usize, usize, usize, usize, &mut [f64]),
    allowed: impl Fn(&[usize]) -> bool,
    draw: impl FnMut() -> f64,
) -> Option<Assignment> {
    assign_bounded(tasks, kinds, width, score, relation, allowed, draw, usize::MAX, |_, _| true)
}

/// Enumerate a reduced product while keeping at least one target per task kind.
/// The first candidate is reserved for continuation. If there is no continuation,
/// put a seeded random candidate first. The limit is soft: coverage takes priority.
/// All callbacks and the returned assignment use indices in the original lists.
/// A feasible but unlisted target may beat the shortlist. Compare with `assign`
/// on small snapshots before drawing conclusions about strategy.
/// `keep(actor, candidate)` retains targets whose worth lies in a partner's choice.
/// It affects coverage only and adds nothing to any value.
#[allow(clippy::too_many_arguments)]
pub fn assign_bounded(
    tasks: &[Vec<Task>],
    kinds: usize,
    width: usize,
    score: impl Fn(usize, &[f64]) -> f64,
    relation: impl Fn(usize, usize, usize, usize, &mut [f64]),
    allowed: impl Fn(&[usize]) -> bool,
    draw: impl FnMut() -> f64,
    limit: usize,
    keep: impl Fn(usize, usize) -> bool,
) -> Option<Assignment> {
    assert!(kinds > 0 && width >= kinds && !tasks.is_empty() && limit > 0);
    if tasks.iter().any(Vec::is_empty) {
        return None;
    }
    let own: Vec<Vec<f64>> = tasks
        .iter()
        .map(|list| {
            list.iter()
                .map(|c| {
                    assert!(c.kind < kinds && c.features.len() == width);
                    debug_assert!(c.features.iter().all(|x| x.is_finite()));
                    let value = score(c.kind, &c.features);
                    assert!(value.is_finite());
                    value
                })
                .collect()
        })
        .collect();

    let list_kinds: Vec<Vec<usize>> = tasks.iter().map(|list| list.iter().map(|c| c.kind).collect()).collect();
    let mut x = vec![0.; width];
    let mut directed = |i: usize, a: usize, j: usize, b: usize| {
        x.fill(0.);
        x[tasks[j][b].kind] = 1.;
        relation(i, a, j, b, &mut x[kinds..]);
        debug_assert!(x.iter().all(|v| v.is_finite()));
        score(kinds + tasks[i][a].kind, &x)
    };
    let table = |i: usize, kept: &[usize], j: usize, others: &[usize]| {
        let mut out = Vec::with_capacity(kept.len() * others.len());
        for &a in kept {
            for &b in others {
                out.push(directed(i, a, j, b) + directed(j, b, i, a));
            }
        }
        out
    };
    assign_tables(&list_kinds, kinds, &own, table, allowed, draw, limit, keep)
}

/// The search itself, for callers that compute whole tables of pair values. `list_kinds` and `own` give the kind and the
/// individual utility of every candidate. `table(i, kept, j, others)` returns the sum of both directed values for
/// every retained candidate of actor `i` (rows) with every one of actor `j` (columns).
#[allow(clippy::too_many_arguments)]
pub fn assign_tables(
    list_kinds: &[Vec<usize>],
    kinds: usize,
    own: &[Vec<f64>],
    mut table: impl FnMut(usize, &[usize], usize, &[usize]) -> Vec<f64>,
    allowed: impl Fn(&[usize]) -> bool,
    mut draw: impl FnMut() -> f64,
    limit: usize,
    keep: impl Fn(usize, usize) -> bool,
) -> Option<Assignment> {
    assert!(limit > 0 && !own.is_empty() && own.iter().all(|list| !list.is_empty()));
    assert!(own.iter().flatten().all(|v| v.is_finite()));
    let lists: Vec<Vec<usize>> = list_kinds.iter().zip(own).enumerate().map(|(i, (list, values))| {
        if list.len() <= limit {
            return (0..list.len()).collect();
        }
        // A neutral founder ties everywhere. Break ties before ranking, rather
        // than always sending it to the first physical target in the map.
        let mut order: Vec<_> = (0..list.len()).map(|a| (a, draw())).collect();
        order.sort_unstable_by(|&(a, u), &(b, v)| {
            values[b].total_cmp(&values[a]).then_with(|| u.total_cmp(&v))
        });
        let mut selected = vec![false; list.len()];
        let mut represented = vec![false; kinds];
        selected[0] = true;
        for a in 0..list.len() {
            if keep(i, a) {
                selected[a] = true;
            }
        }
        for &(a, _) in &order {
            let kind = list[a];
            if !represented[kind] {
                selected[a] = true;
                represented[kind] = true;
            }
        }
        let mut count = selected.iter().filter(|&&v| v).count();
        for (a, _) in order {
            if count >= limit {
                break;
            }
            if !selected[a] {
                selected[a] = true;
                count += 1;
            }
        }
        (0..list.len()).filter(|&a| selected[a]).collect()
    }).collect();

    // Cache both directions together for each unordered pair of actors.
    let n = lists.len();
    let mut pairs = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in 0..i {
            let table = table(i, &lists[i], j, &lists[j]);
            assert!(table.len() == lists[i].len() * lists[j].len() && table.iter().all(|v| v.is_finite()));
            pairs.push((i, j, table));
        }
    }

    // The first actor's candidates are valued together, a line at a time. The others count up like an odometer.
    // Every total adds its terms in the same order: own values by actor, then pairs.
    let width = lists[0].len();
    let first: Vec<f64> = lists[0].iter().map(|&a| own[0][a]).collect();
    let mut line = vec![0.; width];
    // The most that each of the other actors' candidates can add together with the first actor. A line whose bound lies
    // below the best value needs no addition. `slack` is far above any rounding of the sums.
    let max = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let size = |v: &[f64]| v.iter().fold(0., |m: f64, x| m.max(x.abs()));
    let slack = 1e-12 * (own.iter().map(|v| size(v)).sum::<f64>() + pairs.iter().map(|p| size(&p.2)).sum::<f64>());
    let most = max(&first);
    let mut reach: Vec<Vec<f64>> = lists.iter().zip(own).map(|(list, own)| list.iter().map(|&a| own[a]).collect()).collect();
    for (i, j, table) in &pairs {
        if *j == 0 {
            reach[*i].iter_mut().zip(table.chunks_exact(width)).for_each(|(r, row)| *r += max(row))
        }
    }
    // Keep local table offsets separate from the adapter's candidate indices.
    let mut offsets = vec![0; n];
    let mut ids: Vec<usize> = lists.iter().map(|list| list[0]).collect();
    let mut best: Option<Assignment> = None;
    let mut top = f64::NEG_INFINITY;
    let mut tied = 0_u64;
    loop {
        let mut bound = most + slack;
        for i in 1..n {
            bound += reach[i][offsets[i]];
        }
        for (i, j, table) in &pairs {
            if *j > 0 {
                bound += table[offsets[*i] * lists[*j].len() + offsets[*j]];
            }
        }
        if bound >= top {
            line.copy_from_slice(&first);
            for i in 1..n {
                let v = own[i][ids[i]];
                line.iter_mut().for_each(|x| *x += v);
            }
            for &(i, j, ref table) in &pairs {
                let row = &table[offsets[i] * lists[j].len()..][..lists[j].len()];
                if j == 0 {
                    line.iter_mut().zip(row).for_each(|(x, v)| *x += v);
                } else {
                    let v = row[offsets[j]];
                    line.iter_mut().for_each(|x| *x += v);
                }
            }
            // `allowed` is asked only about combinations that would win.
            for (k, &value) in line.iter().enumerate() {
                ids[0] = lists[0][k];
                if value < top || !allowed(&ids) {
                    continue;
                }
                if value > top {
                    top = value;
                    tied = 0;
                }
                tied += 1;
                if tied == 1 || draw() < 1. / tied as f64 {
                    best = Some(Assignment { choices: ids.clone(), value });
                }
            }
        }
        let mut i = 1;
        while i < n && offsets[i] + 1 == lists[i].len() {
            offsets[i] = 0;
            ids[i] = lists[i][0];
            i += 1;
        }
        if i >= n {
            // Never manufacture a legality failure because a necessary target
            // was pruned. Only an infeasible shortlist pays for the full retry.
            if best.is_none() && own.iter().any(|list| list.len() > limit) {
                return assign_tables(list_kinds, kinds, own, table, allowed, draw, usize::MAX, keep);
            }
            return best;
        }
        offsets[i] += 1;
        ids[i] = lists[i][offsets[i]];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn task(kind: usize, fact: f64) -> Task {
        Task {
            kind,
            features: vec![fact, 0., 0., 0.],
        }
    }
    #[test]
    fn two_locally_worse_jobs_can_win_together() {
        // Synthetic weights only. No game-specific action labels.
        let t = [
            vec![task(0, 1.), task(1, 0.)],
            vec![task(0, 1.), task(2, 0.)],
            vec![task(0, 0.)],
        ];
        let solve = |ready: f64| {
            assign(
                &t,
                3,
                4,
                |row, x| match row {
                    0..=2 => x[0],
                    4 => 3. * (x[2] + x[3] - 1.).max(0.),
                    _ => 0.,
                },
                |_, _, _, _, r| r[0] = ready,
                |_| true,
                || 0.5,
            )
            .unwrap()
        };
        assert_eq!(solve(1.).choices, [1, 1, 0]);
        assert_eq!(solve(0.).choices, [0, 0, 0]);
    }
    #[test]
    fn preserve_targets_and_apply_only_joint_exclusions() {
        let t = [vec![task(0, 1.), task(0, 0.)], vec![task(0, 0.)]];
        let solve = |permit: bool| {
            assign(
                &t,
                1,
                4,
                |row, x| if row == 0 { x[0] } else { x[1] },
                |i, a, _, _, r| {
                    if i == 0 && a == 1 {
                        r[0] = 2.
                    }
                },
                |ids| permit || ids[0] == 0,
                || 0.5,
            )
            .unwrap()
        };
        assert_eq!(solve(true).choices, [1, 0]);
        assert_eq!(solve(false).choices, [0, 0]);
    }
    #[test]
    fn no_legal_assignment_does_not_invent_a_job() {
        assert!(
            assign(
                &[vec![task(0, 0.)]],
                1,
                4,
                |_, _| 0.,
                |_, _, _, _, _| {},
                |_| false,
                || 0.
            )
            .is_none()
        );
    }
    #[test]
    fn ties_are_not_forced_by_list_order() {
        let t = [vec![task(0, 0.), task(0, 0.)]];
        let solve = |u| assign(&t, 1, 4, |_, _| 0., |_, _, _, _, _| {}, |_| true, || u).unwrap();
        assert_eq!(solve(0.1).choices, [1]);
        assert_eq!(solve(0.9).choices, [0]);
    }

    #[test]
    fn shortlist_keeps_rare_kind_and_uses_original_target_indices() {
        let t = [
            vec![task(0, 1.), task(0, 0.), task(0, 2.), task(1, -1.)],
            vec![task(0, 1.), task(0, 0.), task(0, 2.)],
        ];
        let solve = |limit| assign_bounded(
            &t, 2, 4,
            |row, x| match row { 0 | 1 => x[0], 3 => x[2], _ => 0. },
            |i, a, _, b, r| if (i, a, b) == (0, 3, 2) { r[0] = 10.; },
            |_| true, || 0.1, limit, |_, _| false,
        ).unwrap();
        assert_eq!(solve(2), solve(100));
        assert_eq!(solve(2).choices, [3, 2]);
    }

    #[test]
    fn continuation_and_feasibility_survive_pruning() {
        let t = [vec![task(0, -1.), task(0, 1.), task(0, 2.)]];
        for required in [0, 1, 2] {
            let a = assign_bounded(
                &t, 1, 4, |_, x| x[0], |_, _, _, _, _| {},
                |ids| ids[0] == required, || 0.2, 1, |_, _| false,
            ).unwrap();
            assert_eq!(a.choices, [required]);
        }
    }

    /// Two targets that look bad alone but fit together are lost without `keep`.
    #[test]
    fn kept_targets_reach_the_pair_values() {
        let t = [
            vec![task(0, 1.), task(1, 0.5), task(1, 0.)],
            vec![task(0, 1.), task(2, 0.5), task(2, 0.)],
        ];
        let solve = |keep: bool| assign_bounded(
            &t, 3, 4,
            |row, x| if row < 3 { x[0] } else { x[3] },
            |i, a, _, b, r| if (i, a, b) == (0, 2, 2) { r[0] = 9. },
            |_| true, || 0.5, 1, |_, a| keep && a > 0,
        ).unwrap().choices;
        assert_eq!(solve(true), [2, 2]);
        assert_eq!(solve(false), [0, 0]);
    }
}
