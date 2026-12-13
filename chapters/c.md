# Appendix C. Implementation patterns for reasoning systems

## C.1 Compute consequences starting from facts
A bottom-up procedure is attractive when many queries reuse the same finite consequences. Termination requires bounds on what can be generated, such as a finite set of ground atoms.

### Saturate a definite-clause program
Start from known facts and repeatedly add supported heads. A worklist avoids scanning every unchanged rule, and keeping just one copy of each derived atom avoids duplicate growth.

### Apply default negation in a justified order
For stratified programs, finish lower layers before checking their negative facts in higher layers. Acyclic dependency through negation gives a clear meaning that an arbitrary procedural rule order does not guarantee.

### Track which assumptions support a consequence
Associate consequences with consistent assumption sets and retain alternatives. Remove supersets only when containment is compatible with your intended explanation criterion and does not lose required provenance.

## C.2 Work backward from a query
A goal-driven procedure avoids deriving unrelated facts. Test repeated subgoals, infinite branches, and fairness; asking one query does not by itself make depth-first search safe from nontermination.

### Return a witness tree
Record the rule used, its substitution, and subproofs. Witnesses let readers audit the answer and detect a bad clause even when its conclusion appears plausible.

### Increase a derivation bound gradually
Run bounded search repeatedly at increasing depth. It may repeat shallow work, but finite-branching search can reach a finite proof that unbounded depth-first execution would never explore.

### Ask only for genuinely missing observations
If a derivation needs an external answer, record the current goal and why no stored fact settles it. Cache the reply with a scope so that a new situation is not treated as a repeated observation.

### Plug in a separate frontier policy
Expose pending goals and branching choices to a search layer. Then compare depth-, breadth-, or cost-oriented traversal without entangling logical rules with queue management.

## C.3 Maintain and prune variable domains
Constraint propagation removes values lacking support; search still may be necessary. Copy or trail domain changes so a backtracked branch cannot corrupt the next candidate.

## C.4 Expose intermediate values during learning
A minimal neural learner separates prediction, loss, derivative calculation, and update. Test each computation on a tiny example that can be checked by hand or finite differences before adding more weights.

## C.5 Repair threats to a causal link
In partial-order planning, a step that negates a protected condition must occur before the producer, after the consumer, or be otherwise made harmless. Do not impose a total order when independent steps can remain unconstrained.

## C.6 Evaluate a factorized distribution
Store probability tables as factors with explicit domains and distinguish restricting evidence from summing out hidden variables. Compare an inference routine with complete enumeration on small examples.

## C.7 Simulate observation and action separately
A toy controller should receive observations through an interface instead of reading hidden simulator state. Record the transition trace and keep action requests separate from modeled confirmation.

## Worked example and review
Use the facts `tagged(sample)` and `stored(sample)` and the rule “tagged and stored implies cataloged.” Saturation adds `cataloged(sample)`; a query-directed proof of that atom instead creates two subgoals and resolves each with a fact. A third unrelated rule about displays need not appear in the proof.

**Q: What can differ between the methods if both return the same answer?** The work performed, order of first results, memory used, and availability of explicit derivation evidence. For recursive programs, termination may differ even when the two procedures are intended to implement the same logic.
