# Appendix A. A vocabulary for checking reasoning

## Separate what holds from what can be proved
A model satisfies a set of sentences; entailment means all models satisfy the query. A proof derives a result by rules. Sound procedures return only entailments; complete procedures can in principle reach every entailment in their intended language.

## Separate unknown from false
An open-world model does not infer falsehood solely from missing evidence. A closed-world inference needs a specified completeness assumption. A default can be withdrawn in light of a stronger fact; a logical entailment survives adding premises as long as entailment is understood in its usual monotonic sense.

## Separate state, solution, and search
A state summarizes a problem configuration. An action generates a successor; a path connects states through actions. Search order is a procedure for exploring candidate paths, not a change to the graph itself.

## Worked example and review
A catalog contains “every journal has a publisher” and “A is a journal.” The sentence “A has some publisher” follows even if a query asking for its name cannot return one. This illustrates the difference between existential entailment and constructing a named witness.

**Q: If a finite search finds no witness, when does that establish falsehood?** Only when the specified domain and procedure make the search exhaustive for the claim, and when existence of a witness in that domain is the relevant semantics.
