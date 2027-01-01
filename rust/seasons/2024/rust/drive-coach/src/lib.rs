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
    mut draw: impl FnMut() -> f64,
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

    let lists: Vec<Vec<usize>> = tasks.iter().zip(&own).enumerate().map(|(i, (list, values))| {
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
            let kind = list[a].kind;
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
    let mut pairs = Vec::new();
    let mut x = vec![0.; width];
    let mut directed = |i: usize, a: usize, j: usize, b: usize| {
        x.fill(0.);
        x[tasks[j][b].kind] = 1.;
        relation(i, a, j, b, &mut x[kinds..]);
        debug_assert!(x.iter().all(|v| v.is_finite()));
        score(kinds + tasks[i][a].kind, &x)
    };
    for i in 0..tasks.len() {
        for j in 0..i {
            let mut table = Vec::with_capacity(lists[i].len() * lists[j].len());
            for &a in &lists[i] {
                for &b in &lists[j] {
                    table.push(directed(i, a, j, b) + directed(j, b, i, a));
                }
            }
            pairs.push((i, j, table));
        }
    }

    // Keep local table offsets separate from the adapter's candidate indices.
    let mut offsets = vec![0; tasks.len()];
    let mut ids = vec![0; tasks.len()];
    let mut best = None;
    let mut top = f64::NEG_INFINITY;
    let mut tied = 0_u64;
    loop {
        if allowed(&ids) {
            let mut value = own.iter().zip(&ids).map(|(row, &a)| row[a]).sum::<f64>();
            for &(i, j, ref table) in &pairs {
                value += table[offsets[i] * lists[j].len() + offsets[j]];
            }
            assert!(value.is_finite());
            if value >= top {
                if value > top {
                    top = value;
                    tied = 0;
                }
                tied += 1;
                if tied == 1 || draw() < 1. / tied as f64 {
                    best = Some(Assignment {
                        choices: ids.clone(),
                        value,
                    });
                }
            }
        }
        let mut i = 0;
        while i < ids.len() && offsets[i] + 1 == lists[i].len() {
            offsets[i] = 0;
            ids[i] = 0;
            i += 1;
        }
        if i == ids.len() {
            // Never manufacture a legality failure because a necessary target
            // was pruned. Only an infeasible shortlist pays for the full retry.
            if best.is_none() && tasks.iter().any(|list| list.len() > limit) {
                return assign(tasks, kinds, width, score, relation, allowed, draw);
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
