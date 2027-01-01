# Shared foundations for DunkTank

## Question

Does a protected population learn stronger play when descendants inherit basic competence? Compare the current nonlinear incubation trainer with a warm start. Keep the game, policy class, observations, mutations, referee, match-margin reward and review rules fixed. No tactical scripts or action rewards.

## Implementation

1. Freeze the existing incubation DunkTank copy and use an isolated copy for both arms. Apply only validated performance changes equally to both. Verify unmodified game behavior before training. Keep the original evaluation engine as referee.
2. Use the same monotonic deadline wrapper for both trainers. Preserve complete selection and confirmation decisions. Stop dispatching work at expiry, discard incomplete decisions and save the last confirmed champion. Record actual elapsed time, completed and discarded calls, seeds, workers and build hashes. Keep the original fixed-budget API and tests working.
3. Current arm starts incubation from zero. Foundation arm spends the first 25% of its total clock developing one shared nonlinear policy from zero with original evolve-style local improvement and fresh confirmation. Use the latest confirmed elite. Save it for a separate diagnostic. Train independent foundations across seeds.
4. Seed one lineage with that elite, two with distinct coordinated mutations of it and one fresh. Retain the elite as the initial champion. Give each lineage protected local development before review. After protection, apply the same retirement, promotion, extension and historical opponent logic as the control. Record parentage, rounds, promotions and retirement. Keep the fresh minority as a way out of a poor foundation.
5. Test inheritance, fresh diversity, exact budget accounting with a fake clock, interrupted confirmation, reproducibility under fixed calls and control compatibility. Check that no evaluation fixture is used in training.

## Predeclared comparison

Run three paired training seeds (11, 22, 33), 900 seconds per arm per seed on four workers, serially on the same machine. Alternate the first arm, starting with current. This is roughly four times the previous 227-second mean. Charge all foundation work to those 900 seconds. Exclude compilation, test evaluation and file export equally. Finish performance benchmarking before the timed study. Restart a disrupted pair in full and document it. Never select a seed or checkpoint based on test results.

Primary outcome is the paired change in final margin against the fixed manual opponent over 200 fresh colour-swapped fixtures per seed. Also measure head-to-head play, zero opponent, foundation alone, lineage behavior and the existing tank, stack, bonus and scoring counters. Use the same unseen fixtures across arms. Report each seed and a paired 95% t interval across training seeds. Three seeds are exploratory. Match counts measure throughput, not the allocation rule. This tests the whole warm-start design and cannot isolate the effect of protection or duration.
